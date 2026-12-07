use crate::config::WindowTag;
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
        let (created, destroyed, renamed, shown, hidden, check_rename, tags) = ext.extract((
            opt(val("on-created")),
            opt(val("on-destroyed")),
            opt(val("on-renamed")),
            opt(val("on-shown")),
            opt(val("on-hidden")),
            opt(val("check-rename")),
            opt(val("window-tags")),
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
        let mut window_tags = vec![];
        if let Some(tags) = tags {
            match tags.parse(&mut WindowTagsParser(self.0)) {
                Ok(t) => window_tags = t,
                Err(e) => log::warn!("Could not parse window-tags: {}", self.0.error(e)),
            }
        }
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
            window_tags,
        })
    }
}

struct WindowTagsParser<'a, 'b, 'c>(&'a Context<'b, 'c>);

impl Parser for WindowTagsParser<'_, '_, '_> {
    type Value = Vec<WindowTag>;
    type Error = WorkspaceHooksParserError;
    const EXPECTED: &'static [DataType] = &[DataType::Array, DataType::Table];

    fn parse_array(&mut self, _span: Span, array: &[Spanned<Value>]) -> ParseResult<Self> {
        let mut res = vec![];
        for el in array {
            match el.parse(&mut WindowTagParser(self.0)) {
                Ok(w) => res.push(w),
                Err(e) => log::warn!("Could not parse window tag: {}", self.0.error(e)),
            }
        }
        Ok(res)
    }

    fn parse_table(
        &mut self,
        span: Span,
        table: &IndexMap<Spanned<String>, Spanned<Value>>,
    ) -> ParseResult<Self> {
        WindowTagParser(self.0)
            .parse_table(span, table)
            .map(|w| vec![w])
    }
}

struct WindowTagParser<'a, 'b, 'c>(&'a Context<'b, 'c>);

impl Parser for WindowTagParser<'_, '_, '_> {
    type Value = WindowTag;
    type Error = WorkspaceHooksParserError;
    const EXPECTED: &'static [DataType] = &[DataType::Table];

    fn parse_table(
        &mut self,
        span: Span,
        table: &IndexMap<Spanned<String>, Spanned<Value>>,
    ) -> ParseResult<Self> {
        let mut ext = Extractor::new(self.0, span, table);
        let (cgroup, tag, format) = ext.extract((
            str("cgroup-regex"),
            str("tag"),
            opt(str("format")),
        ))?;
        let cgroup = Regex::new(cgroup.value)
            .map_err(|e| WorkspaceHooksParserError::Regex(e).spanned(cgroup.span))?;
        Ok(WindowTag {
            cgroup,
            tag: tag.value.to_string(),
            format: format
                .map(|f| f.value.to_string())
                .unwrap_or_else(|| "{tag}: %title".to_string()),
        })
    }
}
