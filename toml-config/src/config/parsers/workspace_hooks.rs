use crate::config::Exec;
use crate::config::SpawnWrapper;
use crate::config::WorkspaceHooks;
use crate::config::context::Context;
use crate::config::extractor::Extractor;
use crate::config::extractor::ExtractorError;
use crate::config::extractor::opt;
use crate::config::extractor::str;
use crate::config::extractor::val;
use crate::config::parser::DataType;
use crate::config::parser::ParseResult;
use crate::config::parser::Parser;
use crate::config::parser::UnexpectedDataType;
use crate::config::parsers::action::ActionParser;
use crate::config::parsers::exec::ExecParser;
use crate::config::parsers::exec::ExecParserError;
use crate::toml::toml_span::Span;
use crate::toml::toml_span::SpannedExt;
use crate::toml::toml_span::Spanned;
use crate::toml::toml_value::Value;
use indexmap::IndexMap;
use regex::Regex;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WorkspaceHooksParserError {
    #[error(transparent)]
    Expected(#[from] UnexpectedDataType),
    #[error(transparent)]
    Extract(#[from] ExtractorError),
    #[error(transparent)]
    Exec(#[from] ExecParserError),
    #[error("Invalid regular expression")]
    Regex(#[source] regex::Error),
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
        let (created, destroyed, renamed, shown, hidden, wrappers) = ext.extract((
            opt(val("on-created")),
            opt(val("on-destroyed")),
            opt(val("on-renamed")),
            opt(val("on-shown")),
            opt(val("on-hidden")),
            opt(val("spawn-wrappers")),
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
        let mut spawn_wrappers = vec![];
        if let Some(wrappers) = wrappers {
            match wrappers.parse(&mut SpawnWrappersParser(self.0)) {
                Ok(w) => spawn_wrappers = w,
                Err(e) => log::warn!("Could not parse spawn-wrappers: {}", self.0.error(e)),
            }
        }
        Ok(WorkspaceHooks {
            on_created: action("on-created", created),
            on_destroyed: action("on-destroyed", destroyed),
            on_renamed: action("on-renamed", renamed),
            on_shown: action("on-shown", shown),
            on_hidden: action("on-hidden", hidden),
            spawn_wrappers,
        })
    }
}

struct SpawnWrappersParser<'a, 'b, 'c>(&'a Context<'b, 'c>);

impl Parser for SpawnWrappersParser<'_, '_, '_> {
    type Value = Vec<SpawnWrapper>;
    type Error = WorkspaceHooksParserError;
    const EXPECTED: &'static [DataType] = &[DataType::Array, DataType::Table];

    fn parse_array(&mut self, _span: Span, array: &[Spanned<Value>]) -> ParseResult<Self> {
        let mut res = vec![];
        for el in array {
            match el.parse(&mut SpawnWrapperParser(self.0)) {
                Ok(w) => res.push(w),
                Err(e) => log::warn!("Could not parse spawn wrapper: {}", self.0.error(e)),
            }
        }
        Ok(res)
    }

    fn parse_table(
        &mut self,
        span: Span,
        table: &IndexMap<Spanned<String>, Spanned<Value>>,
    ) -> ParseResult<Self> {
        SpawnWrapperParser(self.0)
            .parse_table(span, table)
            .map(|w| vec![w])
    }
}

struct SpawnWrapperParser<'a, 'b, 'c>(&'a Context<'b, 'c>);

impl Parser for SpawnWrapperParser<'_, '_, '_> {
    type Value = SpawnWrapper;
    type Error = WorkspaceHooksParserError;
    const EXPECTED: &'static [DataType] = &[DataType::Table];

    fn parse_table(
        &mut self,
        span: Span,
        table: &IndexMap<Spanned<String>, Spanned<Value>>,
    ) -> ParseResult<Self> {
        let mut ext = Extractor::new(self.0, span, table);
        let (workspace, exec, except) = ext.extract((
            str("workspace"),
            val("exec"),
            opt(str("except-programs")),
        ))?;
        let except_programs = match except {
            None => None,
            Some(e) => Some(
                Regex::new(e.value)
                    .map_err(|err| WorkspaceHooksParserError::Regex(err).spanned(e.span))?,
            ),
        };
        let workspace = Regex::new(workspace.value)
            .map_err(|e| WorkspaceHooksParserError::Regex(e).spanned(workspace.span))?;
        let exec: Exec = exec.parse_map(&mut ExecParser(self.0))?;
        Ok(SpawnWrapper {
            workspace,
            except_programs,
            exec,
        })
    }
}
