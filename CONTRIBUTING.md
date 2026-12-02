# Contributing

## AI-generated text

Pull request descriptions MUST NOT be written by AI agents. Write them
yourself.

As an exception, an AI-written description is acceptable if I cannot
recognize it as AI-written.

Bug reports MAY be written by AI agents.

## Development environment (Nix)

`nix develop` provides the Rust toolchain and the libraries that Jay loads at run time
(OpenGL, Vulkan, sqlite). The integration tests need access to `/dev/udmabuf` (on NixOS,
join the `kvm` group):

```
nix develop -c cargo run --features it -- run-tests
```

`nix run .#vm` boots a NixOS guest with a Jay session in a QEMU window, and
`nix run .#vm-test` boots it headless and checks that the compositor starts, shows a
window and renders something. Both need KVM, but no GPU: the guest renders in
software.
