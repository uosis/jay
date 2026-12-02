# A small NixOS guest for trying Jay and for testing that it works under QEMU.
#
# It logs the user `jay` (no password) into a Jay session on the virtio-vga display. The
# host side (QEMU options, display) is up to whoever runs it, see `nix run .#vm` and
# `nix run .#vm-test`. When the kernel command line contains `jay.selftest=1`, the guest
# checks the session and reports on the serial console.
{ jayModule }:
{
  config,
  lib,
  pkgs,
  modulesPath,
  ...
}:

let
  tomlFormat = pkgs.formats.toml { };

  jayConfig = tomlFormat.generate "jay-config.toml" {
    shortcuts = {
      "alt-Return" = {
        type = "exec";
        exec = "alacritty";
      };
      "alt-p" = {
        type = "exec";
        exec = "bemenu-run";
      };
      "alt-q" = "quit";
      "alt-shift-r" = "reload-config-toml";
    };
  };

  selftest = pkgs.writeShellScript "jay-vm-selftest" ''
    export PATH=${
      lib.makeBinPath [
        pkgs.coreutils
        pkgs.gnugrep
        pkgs.util-linux
        pkgs.alacritty
        pkgs.imagemagick
        config.programs.jay.package
      ]
    }
    uid=$(id -u jay)
    as_jay() {
      runuser -u jay -- env XDG_RUNTIME_DIR=/run/user/$uid WAYLAND_DISPLAY=wayland-1 "$@"
    }
    report() { echo "JAY-VM-TEST: $*" > /dev/ttyS0; }

    for _ in $(seq 90); do
      [ -S /run/user/$uid/wayland-1 ] && break
      sleep 1
    done
    [ -S /run/user/$uid/wayland-1 ] || { report "FAIL jay did not start"; exit 1; }

    # the socket is there before the GPU is set up
    for _ in $(seq 30); do
      randr=$(as_jay jay randr 2>&1) && echo "$randr" | grep -q "connectors" && break
      sleep 1
    done
    echo "$randr" | grep -q "connectors" || { report "FAIL no connector: $randr"; exit 1; }
    report "compositor up, $(echo "$randr" | grep -m1 -o 'api: .*')"

    as_jay setsid alacritty >/dev/null 2>&1 &
    for _ in $(seq 60); do
      as_jay jay clients 2>&1 | grep -q alacritty && break
      sleep 1
    done
    as_jay jay clients 2>&1 | grep -q alacritty || { report "FAIL alacritty did not connect"; exit 1; }
    sleep 3
    # What Jay composited. The host also looks at what the virtual display shows.
    as_jay jay screenshot /tmp/jay-vm-shot.png >/dev/null 2>&1 \
      || { report "FAIL jay screenshot"; exit 1; }
    mean=$(magick /tmp/jay-vm-shot.png -format '%[fx:mean]' info:)
    report "screen brightness $mean"
    [ "$(echo "$mean > 0.02" | ${pkgs.bc}/bin/bc -l)" = 1 ] || { report "FAIL the screen is black"; exit 1; }
    report "PASS"
    sleep 600
  '';
in
{
  imports = [
    "${modulesPath}/virtualisation/qemu-vm.nix"
    jayModule
  ];

  networking.hostName = "jay-vm";
  programs.jay.enable = true;

  users.users.jay = {
    isNormalUser = true;
    uid = 1000;
    password = "";
  };
  services.getty.autologinUser = null;
  services.greetd = {
    enable = true;
    settings = {
      initial_session = {
        command = "jay run";
        user = "jay";
      };
      default_session.command = "${pkgs.greetd}/bin/agreety --cmd bash";
    };
  };

  hardware.graphics.enable = true;
  fonts.packages = [ pkgs.dejavu_fonts ];

  systemd.tmpfiles.rules = [
    "d /home/jay/.config 0755 jay users -"
    "d /home/jay/.config/jay 0755 jay users -"
    "L+ /home/jay/.config/jay/config.toml - - - - ${jayConfig}"
  ];

  systemd.services.jay-vm-selftest = {
    description = "Check the Jay session and report on the serial console";
    wantedBy = [ "multi-user.target" ];
    unitConfig.ConditionKernelCommandLine = "jay.selftest=1";
    serviceConfig.ExecStart = selftest;
  };

  virtualisation = {
    graphics = true;
    memorySize = 4096;
    cores = 4;
    resolution = {
      x = 1280;
      y = 800;
    };
    qemu.options = [
      # A plain virtio-vga instead of the default VGA: no 3D, the guest renders in software
      "-vga none"
      "-device virtio-vga,xres=1280,yres=800"
    ];
  };

  boot.initrd.kernelModules = [ "virtio_gpu" ];

  system.stateVersion = lib.trivial.release;
}
