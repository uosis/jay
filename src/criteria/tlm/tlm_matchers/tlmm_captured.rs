use crate::criteria::crit_graph::CritFixedRootCriterion;
use crate::tree::ToplevelData;

pub struct TlmMatchCaptured(pub bool);

fixed_root_criterion!(TlmMatchCaptured, captured);

impl CritFixedRootCriterion<ToplevelData> for TlmMatchCaptured {
    fn matches(&self, data: &ToplevelData) -> bool {
        data.is_captured()
    }
}
