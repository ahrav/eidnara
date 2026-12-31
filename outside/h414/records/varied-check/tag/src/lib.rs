use portable_conformance::{ScriptedProvider, ThroughProgram};

pub fn with_a_reference(road: ThroughProgram<ScriptedProvider>) -> ThroughProgram<ScriptedProvider> {
    road.varied(&portable_conformance::Variation::ALL)
}

#[cfg(feature = "plain")]
pub fn plain(road: ThroughProgram<ScriptedProvider>) -> ThroughProgram<ScriptedProvider> {
    road.varied(portable_conformance::Variation::ALL)
}
