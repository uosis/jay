use crate::config::WorkspaceHooks;
use crate::config::context::Context;
use crate::config::extractor::Extractor;
use crate::config::extractor::ExtractorError;
use crate::config::extractor::opt;
use crate::config::extractor::val;
use crate::config::parser::DataType;
use crate::config::parser::ParseResult;
use crate::config::parser::Parser;
use crate::config::parser::UnexpectedDataType;
use crate::config::parsers::action::ActionParser;
use crate::config::parsers::exec::ExecParser;
use crate::config::parsers::exec::ExecParserError;
use crate::toml::toml_span::Span;
use crate::toml::toml_span::Spanned;
use crate::toml::toml_value::Value;
use indexmap::IndexMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WorkspaceHooksParserError {
    #[error(transparent)]
    Expected(#[from] UnexpectedDataType),
    #[error(transparent)]
    Extract(#[from] ExtractorError),
    #[error(transparent)]
    Exec(#[from] ExecParserError),
}

pub struct WorkspaceHooksParser<'a, 'b, 'c>(pub &'a Context<'b, 'c>);

impl Parser for WorkspaceHooksParser<'_, '_, '_> {
    type Value = WorkspaceHooks;
    type Error = WorkspaceHooksParserError;
    const EXPECTED: &'static [DataType] = &[DataType::Table];

    fn parse_table(
        &mut self,
        span: Span,
        table: &IndexMap<Spanned<String>, Spanned<Value>>,
    ) -> ParseResult<Self> {
        let mut ext = Extractor::new(self.0, span, table);
        let (created, destroyed, renamed, shown, hidden, check_rename, window_moved) = ext.extract((
            opt(val("on-created")),
            opt(val("on-destroyed")),
            opt(val("on-renamed")),
            opt(val("on-shown")),
            opt(val("on-hidden")),
            opt(val("check-rename")),
            opt(val("on-window-workspace-changed")),
        ))?;
        let action = |name: &str, v: Option<Spanned<&Value>>| match v {
            None => None,
            Some(v) => match v.parse(&mut ActionParser(self.0)) {
                Ok(a) => Some(a),
                Err(e) => {
                    log::warn!("Could not parse the {name} action: {}", self.0.error(e));
                    None
                }
            },
        };
        let check_rename = match check_rename {
            None => None,
            Some(v) => match v.parse(&mut ExecParser(self.0)) {
                Ok(e) => Some(e),
                Err(e) => {
                    log::warn!("Could not parse check-rename: {}", self.0.error(e));
                    None
                }
            },
        };
        Ok(WorkspaceHooks {
            on_created: action("on-created", created),
            on_destroyed: action("on-destroyed", destroyed),
            on_renamed: action("on-renamed", renamed),
            on_shown: action("on-shown", shown),
            on_hidden: action("on-hidden", hidden),
            check_rename,
            on_window_workspace_changed: action("on-window-workspace-changed", window_moved),
        })
    }
}
