//! Optional token counts and local settlement evidence for model execution.

use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The largest count that both wire readers can represent as an exact integer.
pub const MAX_TOKEN_COUNT: u64 = (1 << 53) - 1;

/// A representable tally. Input excludes cache reads and writes; output includes reasoning.
/// The tally describes what the harness reported, not what the provider billed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Counts")]
pub struct TokenUsage {
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
}

/// A stored tally as it is read, which is one by the rules of a report alone.
#[derive(Deserialize)]
struct Counts {
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
}

impl TryFrom<Counts> for TokenUsage {
    type Error = &'static str;

    fn try_from(counts: Counts) -> Result<Self, Self::Error> {
        Self::reported(
            counts.input,
            counts.output,
            counts.cache_read,
            counts.cache_write,
        )
        .ok_or("the counts are no tally")
    }
}

impl TokenUsage {
    /// Decodes the optional four-count wire report. An invalid report says nothing about the answer.
    ///
    /// ```
    /// use host_runtime::model_execution::usage::TokenUsage;
    /// use serde_json::json;
    ///
    /// let report = json!({ "input": 12, "output": 5, "cache_read": 4, "cache_write": 0 });
    /// assert!(TokenUsage::from_wire(&report).is_some());
    /// ```
    pub fn from_wire(value: &Value) -> Option<Self> {
        let fields = value.as_object().filter(|fields| fields.len() == 4)?;
        Self::reported(
            fields.get("input")?.as_u64()?,
            fields.get("output")?.as_u64()?,
            fields.get("cache_read")?.as_u64()?,
            fields.get("cache_write")?.as_u64()?,
        )
    }

    /// The tally of a deciding Pi message: a completed or length stop, or the provider's own
    /// content-filter stop. Another error message can carry opening stream counts instead. Pi's
    /// reasoning count, when present, is part of output.
    pub(super) fn from_pi(value: &Value) -> Option<Self> {
        let output = value.get("output")?.as_u64()?;
        let reasoning = match value.get("reasoning") {
            None | Some(Value::Null) => 0,
            Some(reasoning) => reasoning.as_u64()?,
        };
        if output <= reasoning {
            return None;
        }
        Self::reported(
            value.get("input")?.as_u64()?,
            output,
            value.get("cacheRead")?.as_u64()?,
            value.get("cacheWrite")?.as_u64()?,
        )
    }

    /// The tally of the deciding OpenCode step. Its output is net of reasoning, and its input is
    /// net of cache reads and writes. Reasoning alone does not tell how much was written.
    pub(super) fn from_opencode(value: &Value) -> Option<Self> {
        let written = value.get("output")?.as_u64()?;
        if written == 0 {
            return None;
        }
        let cache = value.get("cache")?;
        Self::reported(
            value.get("input")?.as_u64()?,
            written.checked_add(value.get("reasoning")?.as_u64()?)?,
            cache.get("read")?.as_u64()?,
            cache.get("write")?.as_u64()?,
        )
    }

    /// A report that reads nothing, counting cache reads and writes, or that has no output is no
    /// report: the run is then a call without one.
    fn reported(input: u64, output: u64, cache_read: u64, cache_write: u64) -> Option<Self> {
        let read = input.checked_add(cache_read)?.checked_add(cache_write)?;
        if !(1..=MAX_TOKEN_COUNT).contains(&read) || !(1..=MAX_TOKEN_COUNT).contains(&output) {
            return None;
        }
        Some(Self {
            input,
            output,
            cache_read,
            cache_write,
        })
    }

    /// Returns the sum only when every count and the combined read total still fit the wire.
    pub fn checked_add(self, other: Self) -> Option<Self> {
        Self::reported(
            self.input.checked_add(other.input)?,
            self.output.checked_add(other.output)?,
            self.cache_read.checked_add(other.cache_read)?,
            self.cache_write.checked_add(other.cache_write)?,
        )
    }
}

/// What the host knew at its first terminal. An observed run is not proof of a provider charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunObservation {
    /// No harness child was let go, or the terminal proves that the one let go sent no request.
    Unsent,
    /// A run whose harness child was let go past the spawn handshake. The host does not know
    /// whether the child sent a request. The tally belongs to the deciding attempt and can be absent.
    Observed(Option<TokenUsage>),
}

/// A run's bounded observation after settlement, independent of its replay or prompt bytes.
#[derive(Clone)]
pub struct UsageReceipt(Arc<OnceLock<RunObservation>>);

impl UsageReceipt {
    pub(super) fn pending() -> Self {
        Self(Arc::new(OnceLock::new()))
    }

    pub(super) fn settle(&self, observation: RunObservation) {
        let _ = self.0.set(observation);
    }

    /// Returns the first terminal's observation, if one has committed. Does not wait.
    pub fn observation(&self) -> Option<RunObservation> {
        self.0.get().copied()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn both_harnesses_count_reasoning_once_and_keep_a_zero_cache_count() {
        let wire = json!({"input": 12, "output": 7, "cache_read": 4, "cache_write": 0});
        let pi = json!({"input": 12, "output": 7, "reasoning": 2, "cacheRead": 4, "cacheWrite": 0});
        let opencode =
            json!({"input": 12, "output": 5, "reasoning": 2, "cache": {"read": 4, "write": 0}});
        let tally = TokenUsage::from_wire(&wire).unwrap();
        assert_eq!(TokenUsage::from_pi(&pi), Some(tally));
        assert_eq!(TokenUsage::from_opencode(&opencode), Some(tally));
        assert_eq!(json!(tally), wire);
    }

    /// A stored tally is read by the rules of a report. One that is none leaves the row around it without counts.
    #[test]
    fn a_stored_tally_is_read_by_the_rules_of_a_report() {
        #[derive(Deserialize)]
        struct Row {
            calls: u64,
            #[serde(flatten)]
            tokens: Option<TokenUsage>,
        }
        let read = |input: u64, output: u64, cache_read: u64| {
            let tally = json!({"calls": 3, "input": input, "output": output, "cache_read": cache_read, "cache_write": 0});
            let row: Row = serde_json::from_value(tally.clone()).unwrap();
            assert_eq!(row.calls, 3);
            assert_eq!(serde_json::from_value::<TokenUsage>(tally).ok(), row.tokens);
            row.tokens
        };
        assert_eq!(read(0, 7, 4), TokenUsage::reported(0, 7, 4, 0));
        assert!(read(0, 7, 4).is_some());
        for (input, output, cache_read) in [(0, 7, 0), (12, 0, 4), (MAX_TOKEN_COUNT, 7, 1)] {
            assert_eq!(read(input, output, cache_read), None);
        }
    }

    #[test]
    fn input_and_reasoning_alone_do_not_supply_a_tally() {
        for reasoning in [0, 2] {
            let opencode = json!({
                "input": 12, "output": 0, "reasoning": reasoning, "cache": {"read": 0, "write": 0}
            });
            let pi = json!({
                "input": 12, "output": reasoning, "reasoning": reasoning, "cacheRead": 0, "cacheWrite": 0
            });
            assert_eq!(TokenUsage::from_opencode(&opencode), None);
            assert_eq!(TokenUsage::from_pi(&pi), None);
        }
    }

    #[test]
    fn zero_combined_read_is_unreported_but_cached_only_reads_are_valid() {
        for (cache_read, cache_write) in [(0, 0), (4, 0), (0, 4)] {
            let expected = (cache_read + cache_write > 0).then_some(TokenUsage {
                input: 0,
                output: 7,
                cache_read,
                cache_write,
            });
            let wire = json!({"input": 0, "output": 7, "cache_read": cache_read, "cache_write": cache_write});
            let pi = json!({"input": 0, "output": 7, "reasoning": 2, "cacheRead": cache_read, "cacheWrite": cache_write});
            let opencode = json!({"input": 0, "output": 5, "reasoning": 2, "cache": {"read": cache_read, "write": cache_write}});
            assert_eq!(TokenUsage::from_wire(&wire), expected);
            assert_eq!(TokenUsage::from_pi(&pi), expected);
            assert_eq!(TokenUsage::from_opencode(&opencode), expected);
        }
    }

    #[test]
    fn incomplete_or_out_of_range_reports_are_not_counts() {
        for report in [
            json!({"input": 12, "output": 0, "cache_read": 0, "cache_write": 0}),
            json!({"input": 12, "output": 1, "cache_read": 0}),
            json!({"input": 12, "output": 1.5, "cache_read": 0, "cache_write": 0}),
            json!({"input": MAX_TOKEN_COUNT, "output": 1, "cache_read": 1, "cache_write": 0}),
            json!({"input": 12, "output": MAX_TOKEN_COUNT + 1, "cache_read": 0, "cache_write": 0}),
        ] {
            assert_eq!(TokenUsage::from_wire(&report), None, "{report}");
        }
        let at_limit = TokenUsage::reported(MAX_TOKEN_COUNT, 1, 0, 0).unwrap();
        let next = TokenUsage::reported(0, 1, 1, 0).unwrap();
        assert_eq!(at_limit.checked_add(next), None);
    }
}
