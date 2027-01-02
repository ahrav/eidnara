//! Answers are open: decoding ignores unknown fields and capabilities, and each unknown word decodes to the
//! fallback the contract states for it.

use std::num::NonZeroU64;

use serde::de::value::StrDeserializer;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::json::{self, Reader, Text};
use crate::request::{present, word_ok};
use crate::{
    CONTRACT_VERSION_2, HANDLE_BYTES, KEY_BYTES, MAX_LINEAGE_BYTES, MAX_LIST_ENTRIES, MAX_REVISION,
    MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, MAX_WORK_PROMPT_BYTES, MAX_WORK_SYSTEM_BYTES,
    NAME_BYTES, Operation, WORD_BYTES, WORK_ID_BYTES,
};

/// Decodes one answer line, given with or without its line feed; `None` when the line holds [`MAX_LINE_BYTES`]
/// bytes or more before its line feed, holds a line feed within it, or is not an answer of this type. A client
/// discards such a line. A client decodes answers with this function from the line's own bytes. The derived
/// `Deserialize` of the answer types is no step of it and does not keep these rules as a set: alone it reads an
/// object from a JSON array, a `null` `request_id` as absent, a refusal whose `versions` do not decode as the body
/// beside it, and a capability's `retention` and a bound answer's `unsupported` in an answer of any version.
///
/// The value of an unknown member is passed over unread at every depth; the name of every member of an object
/// the decoder reads is read as text. A value of another JSON kind than the defined one, among scalar, list
/// and object, is passed over and is no value of its member. A member defined as a number or a boolean is passed
/// over with its form checked alone and parsed from its own text on the line: a whole number that its type holds,
/// written with its digits alone, or `true` or `false`, is its value, and every other text is none. So a number
/// of another form or past the type's width (`1.0`, `1e400`) is no value, and neither is a quoted string whatever
/// it holds, a lone surrogate escape included, since such a string is not read as text; `null` is none either. A
/// member with no value fails the answer only where the answer reads that member. A string or a number outside the
/// bound its table states is no value of its member either, and so is a source outside the name form; a word this
/// crate does not know keeps its fallback at any length. Bounds that rest on the request (its id, its versions,
/// its limit) are not weighed here, since the line does not hold them, and an id of any length decodes:
/// [`Client`](crate::Client) holds an answer to its request, but for a binding's scope, which it does not compare with
/// what Bind named. A found answer's typed form does not settle whether it fits: [`Coverage::Unavailable`] is both the
/// word `unavailable`, beside which no result fits, and the fallback of an unknown word or of a value that is no
/// string, beside which one does. A transport of its own weighs the decoded string of `outcome` on the line.
/// A capability entry that is no object, lacks `source` or `operations`, or holds a defined
/// member with no value of its type, a `candidates` member that is such a string or `null` among them, is dropped
/// from the capabilities alone, and the answer still decodes. `retention` and `pieces` are
/// defined members under version 2 alone, and unknown ones in an answer of another version. An entry of a bound
/// answer's `unsupported` that is no object, that names no operation this crate knows, `infer` among the words it does
/// not, or that holds no string as its `reason` is dropped in the same way. That member is read under version 2 alone,
/// and one that is no list reads as absent. The decoder compares an entry with neither the Bind nor `capabilities`: a
/// client that is to know what a binding serves reads the three together.
/// A defined string or a read member name that is no Unicode text, a defined member that appears twice, and a
/// present `request_id` or `refusal` that is not a string make the line undecodable, and so does a line that
/// holds neither. A line that holds `refusal` is read from `request_id`, `refusal` and `versions` alone: these are
/// its defined members, every other member is unknown there, and `versions` that do not decode, a list of no entry
/// or of more than [`MAX_LIST_ENTRIES`] among them, read as absent.
///
/// The line is read in place. A value that is passed over costs no allocation, whatever its size, unless more
/// than 64 lists and objects stand open in it at once: its pass then keeps a word for each further 64 of them,
/// or part of 64, in a list that grows as they open. A name and a word are compared where they stand. A string
/// of the answer is allocated once, at its own size, when the answer is built, so a string the outcome does not
/// carry costs none, and a line that is no answer costs nothing where it holds no list and no value with more
/// than 64 lists and objects open in it. A list is the exception: it grows as its entries arrive, as a `Vec`
/// grows, with each entry's strings, so the entries read before a line turns out to hold `refusal`, to lack a
/// member or to be no JSON are allocated and dropped; a list whose every entry is required ends at the first
/// entry that is none. A line that holds `refusal`, and one that does not decode as the type's body, is read a
/// second time, and so is the list of `capabilities`, once `version` is known, and the whole of a bound answer of version
/// 2, for its `unsupported`.
///
/// [`MAX_LINE_BYTES`]: crate::MAX_LINE_BYTES
/// [`MAX_LIST_ENTRIES`]: crate::MAX_LIST_ENTRIES
pub fn decode_answer<T: Answer>(line: &[u8]) -> Option<T> {
    decode_noted(line).map(|(answer, _)| answer)
}

// Each source that a request may ask has a bit of `decode_noted`'s mask.
const _: () = assert!(MAX_LIST_ENTRIES <= u32::BITS as usize);

/// [`decode_answer`], with what the typed answer does not tell: one bit for each report of a found answer, the first
/// report's lowest, set where its `outcome` spells `denied` or `unavailable`. An outcome that reads as `unavailable`
/// by its fallback alone sets none. Reports past the 32nd have no bit; no request asks so many sources.
pub(crate) fn decode_noted<T: Answer>(line: &[u8]) -> Option<(T, u32)> {
    let text = json::text(line)?;
    let mut unsearched = 0;
    let body = T::body(&mut Reader::new(text), &mut unsearched);
    let answer = body.or_else(|| refused(&mut Reader::new(text)))?;
    Some((answer, unsearched))
}

/// One of the seven answer types, `BindAnswer`, `FindAnswer`, `ReadAnswer`, `ReachAnswer`, `EndAnswer`,
/// `WriteAnswer` and `CaptureAnswer`; no other crate implements it.
/// A line's own bytes decode to one through [`decode_answer`], the one entry point for answers.
pub trait Answer: DeserializeOwned + Sealed {}

impl Answer for BindAnswer {}
impl Answer for FindAnswer {}
impl Answer for ReadAnswer {}
impl Answer for ReachAnswer {}
impl Answer for EndAnswer {}
impl Answer for WriteAnswer {}
impl Answer for CaptureAnswer {}

pub trait Sealed: Sized {
    /// Reads a whole line with no `refusal` as the type's body; it reads the members the type's `Deserialize`
    /// reads and changes with it. `None` also for a line that holds `refusal`, which [`refused`] reads. A body with
    /// source reports sets their bits of [`decode_noted`] in `unsearched`.
    fn body(line: &mut Reader, unsearched: &mut u32) -> Option<Self>;

    /// The refusal of this type that holds `refusal`, as the type reads the word, and `versions`, the text of
    /// the line's member of that name, where the type keeps it.
    fn refused(request_id: Option<String>, refusal: Refusal, versions: Option<&str>) -> Self;
}

/// Reads a whole line that holds `refusal` from the three members a refusal is read from; `None` for a line
/// that holds none.
fn refused<T: Answer>(line: &mut Reader) -> Option<T> {
    let (mut request_id, mut refusal, mut versions) = (None, None, None);
    line.object(&["request_id", "refusal", "versions"], |line, member| {
        match member {
            0 => request_id = Some(line.string()?),
            1 => refusal = line.string()?,
            2 => versions = Some(line.raw()?),
            _ => return None,
        }
        Some(())
    })?;
    let refusal = named(refusal?)?;
    // A refusal may carry no request id; one that is present is a string. Its text is taken when nothing can
    // make the line undecodable any more, text behind the object among it.
    line.ended().then_some(())?;
    let request_id = match request_id {
        Some(request_id) => Some(request_id?.into_string()),
        None => None,
    };
    Some(T::refused(request_id, refusal, versions))
}

/// What the lookup of a word gives where the word's type holds none of that spelling. It keeps no message, so
/// that a word this crate does not know costs no allocation.
#[derive(Debug)]
struct Unknown;

impl std::fmt::Display for Unknown {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a word this crate does not know")
    }
}

impl std::error::Error for Unknown {}

impl serde::de::Error for Unknown {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        Self
    }
}

/// The word of `T` that a string spells, by the type's own `Deserialize`. No word of this crate is longer than
/// the contract's longest word.
fn named<T: DeserializeOwned>(word: Text) -> Option<T> {
    let mut spelled = [0; WORD_BYTES.1];
    T::deserialize(StrDeserializer::<Unknown>::new(word.word(&mut spelled))).ok()
}

/// Reads a whole line that answers its request's id and one outcome word, as a `reach` and an `end` do: the id and the
/// word, `None` within for one that `T` does not hold. An outcome that is no string is such a word.
fn outcome_alone<T: DeserializeOwned>(line: &mut Reader) -> Option<(String, Option<T>)> {
    let (mut request_id, mut outcome) = (None, None);
    line.object(&["request_id", "outcome", "refusal"], |line, member| {
        match member {
            0 => request_id = line.string()?,
            1 => outcome = Some(line.string()?),
            _ => return None,
        }
        Some(())
    })?;
    let request_id = request_id?;
    line.ended().then_some(())?;
    let outcome = outcome?.and_then(named);
    Some((request_id.into_string(), outcome))
}

/// The word of a member that is absent or holds a string; `None` for a member that holds another value.
fn optional<T: DeserializeOwned>(member: Option<Option<Text>>) -> Option<Option<T>> {
    match member {
        Some(word) => named(word?).map(Some),
        None => Some(None),
    }
}

/// Reads the value of a member defined as a list: the entries `entry` gives, in their order. `None` within
/// stands for a value that is no list, which is passed over. Where `every` entry is required, the read ends at
/// the first entry `entry` gives nothing for, with `None`; where not, such an entry is left out.
fn entries<'a, T>(
    line: &mut Reader<'a>,
    every: bool,
    mut entry: impl FnMut(&mut Reader<'a>) -> Option<Option<T>>,
) -> Option<Option<Vec<T>>> {
    let mut entries = Vec::new();
    let list = line.list(|line| {
        match entry(line)? {
            Some(entry) => entries.push(entry),
            None if every => return None,
            None => {}
        }
        Some(())
    })?;
    Some(list.then_some(entries))
}

/// The bounds of a member that is held to no count of bytes here: a word, whose unknown spellings have their
/// fallback at any length, and a source, whose form [`is_name`] weighs.
const ANY_LENGTH: (usize, usize) = (0, usize::MAX);

/// Reads the value of a member defined as an object whose defined members are strings, each of `names` with its
/// fewest and most bytes in `bounds`. For each it gives `None` where the object holds no such member, and `None`
/// within where the member holds no string within its bounds. A value that is no object is passed over and reads as
/// an object with no member.
fn strings<'a, const N: usize>(
    line: &mut Reader<'a>,
    names: [&str; N],
    bounds: [(usize, usize); N],
) -> Option<[Option<Option<Text<'a>>>; N]> {
    let mut strings = [None; N];
    line.object(&names, |line, member| {
        let text = line.string()?;
        strings[member] = Some(text.filter(|text| text.within(bounds[member])));
        Some(())
    })?;
    Some(strings)
}

/// Whether the string is of the form of a source name.
fn is_name(text: &Text) -> bool {
    word_ok(text.word(&mut [0; WORD_BYTES.1]))
}

/// Reads the value of a member defined as a revision; `None` within stands for a value that is none.
fn revision(line: &mut Reader) -> Option<Option<u64>> {
    let revision = line.raw()?.parse().ok();
    Some(revision.filter(|revision| *revision <= MAX_REVISION))
}

impl Sealed for BindAnswer {
    fn body(line: &mut Reader, _: &mut u32) -> Option<Self> {
        let (mut request_id, mut version, mut handle) = (None, None, None);
        let (mut capabilities, mut scope) = (None, [None; 2]);
        let mut whole = line.clone();
        let members = [
            "request_id",
            "version",
            "handle",
            "capabilities",
            "scope",
            "refusal",
        ];
        line.object(&members, |line, member| {
            match member {
                0 => request_id = line.string()?,
                1 => version = line.raw()?.parse().ok(),
                2 => handle = line.string()?.filter(|handle| handle.within(HANDLE_BYTES)),
                3 => capabilities = Some(line.raw()?),
                4 => scope = strings(line, ["workspace", "principal"], [NAME_BYTES; 2])?,
                _ => return None,
            }
            Some(())
        })?;
        let [Some(Some(workspace)), Some(Some(principal))] = scope else {
            return None;
        };
        let (request_id, version, handle) = (request_id?, version?, handle?);
        line.ended().then_some(())?;
        // `version`, which says whether an entry's `retention` is defined, may stand behind the list.
        let classed = version == CONTRACT_VERSION_2;
        let mut list = Reader::new(capabilities?);
        let capabilities = entries(&mut list, false, |entry| capability(entry, classed))??;
        // `unsupported` is a member under version 2 alone, so it is read in a pass of its own once the version is known,
        // and a line of another version may hold anything there.
        let mut unsupported = None;
        if classed {
            whole.object(&["unsupported"], |line, _| {
                unsupported = entries(line, false, self::unsupported)?;
                Some(())
            })?;
        }
        let unsupported = unsupported.unwrap_or_default();
        Some(Self {
            request_id: Some(request_id.into_string()),
            body: BindBody::Bound {
                version,
                handle: handle.into_string(),
                capabilities,
                unsupported,
                scope: BindingScope {
                    workspace: workspace.into_string(),
                    principal: principal.into_string(),
                },
            },
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, versions: Option<&str>) -> Self {
        let refusal = of_bind(refusal);
        // A list with an entry that is no version, or with none or too many, gives no version at all. The read ends
        // at the first entry past the bound.
        let mut read = 0;
        let version = |line: &mut Reader| {
            read += 1;
            let version = line.raw()?.parse().ok();
            Some(version.filter(|_| read <= MAX_LIST_ENTRIES))
        };
        let versions = versions
            .and_then(|list| entries(&mut Reader::new(list), true, version)?)
            .filter(|versions| !versions.is_empty());
        Self {
            request_id,
            body: BindBody::Refused { refusal, versions },
        }
    }
}

/// Reads one entry of `capabilities`; `None` within stands for an entry that is no capability, which is left out.
/// `retention` and `pieces` are members of it where the answer is `classed`.
fn capability<'a>(line: &mut Reader<'a>, classed: bool) -> Option<Option<Capability>> {
    let (mut source, mut operations, mut candidates) = (None, None, Some(false));
    let (mut retention, mut pieces) = (None, Some(false));
    let mut read = |line: &mut Reader<'a>, member| {
        match member {
            0 => source = line.string()?.filter(is_name),
            // An entry that is no string or no word this crate knows is left out.
            1 => operations = entries(line, false, |line| Some(line.string()?.and_then(named)))?,
            2 => candidates = line.raw()?.parse().ok(),
            3 => retention = Some(line.string()?),
            4 => pieces = line.raw()?.parse().ok(),
            _ => return None,
        }
        Some(())
    };
    if classed {
        let members = ["source", "operations", "candidates", "retention", "pieces"];
        line.object(&members, &mut read)?;
    } else {
        line.object(&["source", "operations", "candidates"], &mut read)?;
    }
    let (Some(source), Some(operations), Some(candidates), Some(retention), Some(pieces)) =
        (source, operations, candidates, optional(retention), pieces)
    else {
        return Some(None);
    };
    Some(Some(Capability {
        source: source.into_string(),
        operations,
        candidates,
        retention,
        pieces,
    }))
}

/// Reads one entry of `unsupported`; `None` within stands for an entry that is left out.
fn unsupported(line: &mut Reader) -> Option<Option<Unsupported>> {
    let [operation, reason] = strings(line, ["operation", "reason"], [ANY_LENGTH; 2])?;
    let operation = operation.flatten().and_then(named);
    let entry = operation.zip(reason.flatten().and_then(named));
    Some(entry.map(|(operation, reason)| Unsupported { operation, reason }))
}

impl Sealed for FindAnswer {
    fn body(line: &mut Reader, unsearched: &mut u32) -> Option<Self> {
        let (mut request_id, mut results, mut sources) = (None, None, None);
        let members = ["request_id", "results", "sources", "refusal"];
        line.object(&members, |line, member| {
            match member {
                0 => request_id = line.string()?,
                1 => results = entries(line, true, find_result)?,
                2 => {
                    // The bit of the report in hand, which the shift drops behind the 32nd.
                    let mut place = 1;
                    sources = entries(line, true, |line| {
                        let report = source_report(line, unsearched, place);
                        place <<= 1;
                        report
                    })?;
                }
                _ => return None,
            }
            Some(())
        })?;
        let (request_id, results, sources) = (request_id?, results?, sources?);
        line.ended().then_some(())?;
        Some(Self {
            request_id: Some(request_id.into_string()),
            body: FindBody::Found { results, sources },
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, _: Option<&str>) -> Self {
        let refusal = of_request(refusal);
        Self {
            request_id,
            body: FindBody::Refused { refusal },
        }
    }
}

/// Reads one entry of `results`; `None` within stands for an entry that is no result.
fn find_result(line: &mut Reader) -> Option<Option<FindResult>> {
    let (mut source, mut key, mut revision) = (None, None, None);
    let (mut label, mut provenance) = (None, None);
    let members = ["source", "key", "revision", "label", "provenance"];
    line.object(&members, |line, member| {
        match member {
            0 => source = line.string()?.filter(is_name),
            1 => key = line.string()?.filter(|key| key.within(KEY_BYTES)),
            2 => revision = self::revision(line)?,
            3 => label = Some(line.string()?),
            4 => {
                let names = ["scope", "author", "applies_to"];
                provenance = Some(strings(line, names, [ANY_LENGTH, NAME_BYTES, NAME_BYTES])?);
            }
            _ => return None,
        }
        Some(())
    })?;
    let (Some(source), Some(key), Some(revision), Some(label)) =
        (source, key, revision, optional(label))
    else {
        return Some(None);
    };
    let provenance = match provenance {
        Some(members) => match attribution(members) {
            None => return Some(None),
            stated => stated,
        },
        None => None,
    };
    Some(Some(FindResult {
        source: source.into_string(),
        key: key.into_string(),
        revision,
        label,
        provenance,
    }))
}

/// The `scope`, `author` and `applies_to` of a provenance; `None` where it holds no scope, or another of the three with
/// no value of its type. Such a name does not read as an absent one: under version 2, an absent `applies_to` says that
/// the store names no principal the record applies to.
fn attribution([scope, author, applies_to]: [Option<Option<Text>>; 3]) -> Option<Attribution> {
    let scope = named(scope??)?;
    if matches!((&author, &applies_to), (Some(None), _) | (_, Some(None))) {
        return None;
    }
    Some(Attribution {
        scope,
        author: author.flatten().map(Text::into_string),
        applies_to: applies_to.flatten().map(Text::into_string),
    })
}

/// Reads one entry of `sources`, whose bit in `unsearched` is `place`; `None` within stands for an entry that is no
/// report.
fn source_report(
    line: &mut Reader,
    unsearched: &mut u32,
    place: u32,
) -> Option<Option<SourceReport>> {
    let names = ["source", "outcome", "gap", "freshness"];
    let [source, outcome, gap, freshness] = strings(line, names, [ANY_LENGTH; 4])?;
    let (Some(source), Some(outcome)) = (source.flatten().filter(is_name), outcome) else {
        return Some(None);
    };
    let (gap, freshness) = (
        gap.flatten().and_then(named),
        freshness.flatten().and_then(named),
    );
    // An outcome that is no string reads as a word this crate does not know.
    let mut spelled = [0; WORD_BYTES.1];
    let word = outcome.map(|outcome| outcome.word(&mut spelled));
    if let Some("denied" | "unavailable") = word {
        *unsearched |= place;
    }
    let coverage = match word {
        Some("complete") => freshness.map(|freshness| Coverage::Complete { freshness }),
        Some("partial") => gap
            .zip(freshness)
            .map(|(gap, freshness)| Coverage::Partial { gap, freshness }),
        Some("denied") => Some(Coverage::Denied),
        _ => Some(Coverage::Unavailable),
    };
    Some(coverage.map(|coverage| SourceReport {
        source: source.into_string(),
        coverage,
    }))
}

impl Sealed for ReadAnswer {
    fn body(line: &mut Reader, _: &mut u32) -> Option<Self> {
        let (mut request_id, mut outcome, mut revision, mut key) = (None, None, None, None);
        let (mut content, mut provenance) = ([None; 3], [None; 6]);
        let mut again = line.clone();
        let names = ["category", "summary", "rationale"];
        let bounds = [(0, MAX_TEXT_FIELD_BYTES); 3];
        let members = [
            "request_id",
            "outcome",
            "revision",
            "key",
            "content",
            "provenance",
            "refusal",
        ];
        line.object(&members, |line, member| {
            match member {
                0 => request_id = line.string()?,
                1 => outcome = Some(line.string()?),
                2 => revision = self::revision(line)?,
                3 => key = line.string()?.filter(|key| key.within(KEY_BYTES)),
                4 => content = strings(line, names, bounds)?,
                5 => {
                    let names = [
                        "source_kind",
                        "lineage",
                        "label",
                        "scope",
                        "author",
                        "applies_to",
                    ];
                    let bounds = [
                        (0, MAX_SOURCE_KIND_BYTES),
                        (0, MAX_LINEAGE_BYTES),
                        ANY_LENGTH,
                        ANY_LENGTH,
                        NAME_BYTES,
                        NAME_BYTES,
                    ];
                    provenance = strings(line, names, bounds)?;
                }
                _ => return None,
            }
            Some(())
        })?;
        let request_id = request_id?;
        line.ended().then_some(())?;
        // An outcome that is no string reads as a word this crate does not know, and a member is weighed only
        // under the outcome that carries it.
        let mut spelled = [0; WORD_BYTES.1];
        let outcome = match outcome?.map(|outcome| outcome.word(&mut spelled)) {
            Some(word @ ("content" | "piece")) => {
                let (mut texts, mut ends) = (content, None);
                if word == "piece" {
                    texts = [None; 3];
                    // These three are members of this outcome alone. Beside another each is an unknown one, as to a client
                    // from before, which takes the line whatever they hold.
                    let (mut next, mut length) = (None, None);
                    again.object(&["piece", "next", "length"], |line, member| {
                        match member {
                            0 => texts = strings(line, names, bounds)?,
                            1 => next = Some(self::revision(line)?.and_then(NonZeroU64::new)),
                            _ => length = self::revision(line)?,
                        }
                        Some(())
                    })?;
                    // A `next` of no value would read as the last piece's.
                    ends = Some((next.map_or(Some(None), |next| next.map(Some))?, length?));
                }
                let [
                    Some(Some(category)),
                    Some(Some(summary)),
                    Some(Some(rationale)),
                ] = texts
                else {
                    return None;
                };
                let [
                    Some(Some(source_kind)),
                    Some(Some(lineage)),
                    label,
                    stored @ ..,
                ] = provenance
                else {
                    return None;
                };
                let (revision, label) = (revision?, optional(label)?);
                let attribution = attribution(stored)?;
                let whole = ReadOutcome::Content {
                    revision,
                    content: MemoryContent {
                        category: category.into_string(),
                        summary: summary.into_string(),
                        rationale: rationale.into_string(),
                    },
                    provenance: Provenance {
                        source_kind: source_kind.into_string(),
                        lineage: lineage.into_string(),
                        label,
                        scope: attribution.scope,
                        author: attribution.author,
                        applies_to: attribution.applies_to,
                    },
                };
                match ends {
                    Some((next, length)) => whole.into_piece(next, length),
                    None => whole,
                }
            }
            Some("changed") => ReadOutcome::Changed {
                revision: revision?,
                key: key?.into_string(),
            },
            Some("missing") => ReadOutcome::Missing,
            Some("denied") => ReadOutcome::Denied,
            _ => ReadOutcome::Unavailable,
        };
        Some(Self {
            request_id: Some(request_id.into_string()),
            body: ReadBody::Answered(outcome),
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, _: Option<&str>) -> Self {
        let refusal = of_request(refusal);
        Self {
            request_id,
            body: ReadBody::Refused { refusal },
        }
    }
}

impl Sealed for ReachAnswer {
    fn body(line: &mut Reader, _: &mut u32) -> Option<Self> {
        let (request_id, outcome) = outcome_alone(line)?;
        Some(Self {
            request_id: Some(request_id),
            body: ReachBody::Answered {
                outcome: outcome.unwrap_or(ReachOutcome::Unrecognized),
            },
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, _: Option<&str>) -> Self {
        let refusal = of_reach(refusal);
        Self {
            request_id,
            body: ReachBody::Refused { refusal },
        }
    }
}

impl Sealed for EndAnswer {
    fn body(line: &mut Reader, _: &mut u32) -> Option<Self> {
        let (request_id, outcome) = outcome_alone(line)?;
        Some(Self {
            request_id: Some(request_id),
            body: EndBody::Answered {
                outcome: outcome.unwrap_or(EndOutcome::Unrecognized),
            },
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, _: Option<&str>) -> Self {
        let refusal = of_request(refusal);
        Self {
            request_id,
            body: EndBody::Refused { refusal },
        }
    }
}

impl Sealed for WriteAnswer {
    fn body(line: &mut Reader, _: &mut u32) -> Option<Self> {
        let (mut request_id, mut outcome, mut key, mut revision) = (None, None, None, None);
        let members = ["request_id", "outcome", "key", "revision", "refusal"];
        line.object(&members, |line, member| {
            match member {
                0 => request_id = line.string()?,
                1 => outcome = Some(line.string()?),
                2 => key = line.string()?.filter(|key| key.within(KEY_BYTES)),
                3 => revision = self::revision(line)?,
                _ => return None,
            }
            Some(())
        })?;
        let request_id = request_id?;
        line.ended().then_some(())?;
        // As in a Read's answer, an outcome that is no string reads as an unknown word, and the pair is weighed only
        // under an outcome that carries it.
        let mut spelled = [0; WORD_BYTES.1];
        let outcome = match outcome?.map(|outcome| outcome.word(&mut spelled)) {
            Some("written") => WriteOutcome::Written {
                revision: revision?,
                key: key?.into_string(),
            },
            Some("changed") => WriteOutcome::Changed {
                revision: revision?,
                key: key?.into_string(),
            },
            Some("missing") => WriteOutcome::Missing,
            Some("denied") => WriteOutcome::Denied,
            _ => WriteOutcome::Unavailable,
        };
        Some(Self {
            request_id: Some(request_id.into_string()),
            body: WriteBody::Answered(outcome),
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, _: Option<&str>) -> Self {
        let refusal = of_write(refusal);
        Self {
            request_id,
            body: WriteBody::Refused { refusal },
        }
    }
}

impl Sealed for CaptureAnswer {
    fn body(line: &mut Reader, _: &mut u32) -> Option<Self> {
        let (mut request_id, mut outcome) = (None, None);
        let (mut work_id, mut system, mut prompt) = (None, None, None);
        let (mut max_output_tokens, mut lease_ms) = (None, None);
        let members = [
            "request_id",
            "outcome",
            "work_id",
            "system",
            "prompt",
            "max_output_tokens",
            "lease_ms",
            "refusal",
        ];
        line.object(&members, |line, member| {
            match member {
                0 => request_id = line.string()?,
                1 => outcome = Some(line.string()?),
                2 => work_id = line.string()?.filter(|id| id.within(WORK_ID_BYTES)),
                3 => {
                    system = line
                        .string()?
                        .filter(|of| of.within((0, MAX_WORK_SYSTEM_BYTES)))
                }
                4 => {
                    prompt = line
                        .string()?
                        .filter(|of| of.within((0, MAX_WORK_PROMPT_BYTES)))
                }
                5 => max_output_tokens = line.raw()?.parse().ok().filter(|most| *most >= 1),
                6 => lease_ms = line.raw()?.parse().ok(),
                _ => return None,
            }
            Some(())
        })?;
        let request_id = request_id?;
        line.ended().then_some(())?;
        // As in a `write`'s answer, an outcome that is no string reads as an unknown word, and the members of a lease are
        // weighed only under the outcome that carries them.
        let mut spelled = [0; WORD_BYTES.1];
        let outcome = match outcome?.map(|outcome| outcome.word(&mut spelled)) {
            Some("accepted") => CaptureOutcome::Accepted,
            Some("idle") => CaptureOutcome::Idle,
            Some("work") => {
                let (work_id, system, prompt) = (work_id?, system?, prompt?);
                CaptureOutcome::Work(LeasedWork {
                    max_output_tokens: max_output_tokens?,
                    lease_ms: lease_ms?,
                    work_id: work_id.into_string(),
                    system: system.into_string(),
                    prompt: prompt.into_string(),
                })
            }
            Some("taken") => CaptureOutcome::Taken,
            Some("expired") => CaptureOutcome::Expired,
            Some("denied") => CaptureOutcome::Denied,
            _ => CaptureOutcome::Unavailable,
        };
        Some(Self {
            request_id: Some(request_id.into_string()),
            body: CaptureBody::Answered(outcome),
        })
    }

    fn refused(request_id: Option<String>, refusal: Refusal, _: Option<&str>) -> Self {
        let refusal = of_capture(refusal);
        Self {
            request_id,
            body: CaptureBody::Refused { refusal },
        }
    }
}

/// A refusal word. A provider sends the defined words alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Refusal {
    UnsupportedVersion,
    MalformedRequest,
    DirectoryUnresolved,
    ReservedPathPresent,
    DaemonUnreachable,
    AlreadyBound,
    /// A running daemon answered the gateway and gave it no connection; in release 1, as a rule, because every
    /// connection of the daemon is in use; in release 1 also where the gateway's own process fails to set up the
    /// connection the daemon granted, unless that setup runs past the time limit of the connect, which answers
    /// `daemon_unreachable`.
    DaemonBusy,
    /// On a `write` alone: an earlier write under its `write_id` took effect, and this one is another, or the text of the
    /// record that the earlier one wrote has been erased. This one takes no effect.
    WriteIdReused,
    RecordProtected,
    /// On a `capture` alone: a part of the `offer` names a source of another class than `durable`, or, on a binding that
    /// has answered `reached`, a part of `assistant` states no `source`. No part is taken in. [`crate::Part::source`] has
    /// what a host states there, and which part it leaves out.
    UnsupportedUse,
    /// Decoded from a refusal word this crate does not know, and from a known one that the answer's operation does not
    /// answer: on Find, Read and `end` every word but `malformed_request`; on Bind the two words of a `write` and the one of
    /// a `capture`; on `reach` those three, `already_bound` and `unsupported_version`; on `write` every word but
    /// `malformed_request` and its own two; and on `capture` every word but `malformed_request` and its own one. A client
    /// reads it as not retryable. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

impl Refusal {
    pub fn retryable(self) -> bool {
        matches!(self, Self::DaemonUnreachable | Self::DaemonBusy)
    }
}

/// Bind's answer. A line's own bytes decode to it through [`decode_answer`] alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten)]
    pub body: BindBody,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BindBody {
    /// A refused Bind. `refusal`, its word `unsupported_version` and `versions` keep their names, types and
    /// meanings in every version, so a host of any version learns from them which versions a build serves.
    Refused {
        #[serde(
            deserialize_with = "bind_refusal",
            serialize_with = "known_bind_refusal"
        )]
        refusal: Refusal,
        /// With `unsupported_version`, the versions the build serves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        versions: Option<Vec<u32>>,
    },
    /// A bound Bind: an answer with no `refusal`. `request_id` and `version` keep their names, types and meanings
    /// in every version. A host takes no binding of a `version` it did not offer; the decoder holds no offer.
    Bound {
        version: u32,
        handle: String,
        #[serde(deserialize_with = "known")]
        capabilities: Vec<Capability>,
        /// What the binding does not serve though its Bind and `capabilities` both list it. Under version 1 it is empty,
        /// also where the two list an operation that version 2 alone serves, and it does not tell of a `capture` that is
        /// not served since Bind's `sources` lists no `memory`. The derive reads it under every version,
        /// and [`decode_answer`] under version 2 alone.
        #[serde(
            default,
            skip_serializing_if = "Vec::is_empty",
            deserialize_with = "known"
        )]
        unsupported: Vec<Unsupported>,
        scope: BindingScope,
    },
}

/// The debug form of a bound answer prints a fixed word in place of the handle; every other field is printed.
impl std::fmt::Debug for BindBody {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused { refusal, versions } => formatter
                .debug_struct("Refused")
                .field("refusal", refusal)
                .field("versions", versions)
                .finish(),
            Self::Bound {
                version,
                capabilities,
                unsupported,
                scope,
                ..
            } => formatter
                .debug_struct("Bound")
                .field("version", version)
                .field("handle", &format_args!("redacted"))
                .field("capabilities", capabilities)
                .field("unsupported", unsupported)
                .field("scope", scope)
                .finish(),
        }
    }
}

/// A source the build serves and the operations it serves there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub source: String,
    #[serde(deserialize_with = "known_words")]
    pub operations: Vec<Operation>,
    /// Whether a Find of this source takes `candidates`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub candidates: bool,
    /// The class the answer names, an unknown word read as [`Retention::Durable`]; `None` where it names none, as under
    /// version 1. A client reads it through [`Capability::retention_class`]. [`decode_answer`] reads the member under
    /// version 2 alone; the derived `Deserialize` of this type sees no version and reads it wherever it stands.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word"
    )]
    pub retention: Option<Retention>,
    /// Whether a Read of this source takes `from`. [`decode_answer`] reads the member under version 2 alone, as
    /// `retention`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pieces: bool,
}

impl Capability {
    /// The class a client reads: the one named, else [`Retention::Durable`]. What the contract says that a provider keeps of
    /// `host_records`, which is nothing, and of `host_references` holds whether or not its class is named.
    #[must_use]
    pub fn retention_class(&self) -> Retention {
        self.retention.unwrap_or(Retention::Durable)
    }
}

/// A source's retention class: what a provider keeps of the source. It says nothing of what a host or a harness keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Retention {
    /// Identifiers and the metadata the host permits: no content, no length of content and no digest of content.
    Reference,
    /// No content and no digest of it. Of `host_records`, the contract's one source of this class, nothing is kept.
    Transient,
    /// The records, in the provider's store. The class says nothing of when a record ends.
    /// Decoded also from a retention word this crate does not know.
    #[serde(other)]
    Durable,
}

/// An operation that a binding of version 2 does not serve though the build lists it, and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsupported {
    /// One of the words of Bind's `operations`. An entry of the line with a word this crate does not know is left out.
    #[serde(deserialize_with = "word")]
    pub operation: Operation,
    #[serde(deserialize_with = "word")]
    pub reason: UnsupportedReason,
}

/// Why a binding does not serve an operation that its build lists. A client reads every reason as not served.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum UnsupportedReason {
    /// The operation needs model work, and Bind's `operations` did not list `infer`.
    NeedsInference,
    /// Decoded from a reason word this crate does not know: the operation is not served. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

/// The workspace and the principal that Bind named. A `reach` gives the binding further workspaces, which this does not
/// show.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingScope {
    pub workspace: String,
    pub principal: String,
}

/// The debug form prints a fixed word in place of the workspace id, and the principal as it is.
impl std::fmt::Debug for BindingScope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BindingScope")
            .field("workspace", &format_args!("redacted"))
            .field("principal", &self.principal)
            .finish()
    }
}

/// Find's answer. A line's own bytes decode to it through [`decode_answer`] alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten)]
    pub body: FindBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FindBody {
    Refused {
        #[serde(
            deserialize_with = "request_refusal",
            serialize_with = "known_request_refusal"
        )]
        refusal: Refusal,
    },
    /// Results in rank order, and one report for each requested source.
    Found {
        results: Vec<FindResult>,
        sources: Vec<SourceReport>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindResult {
    pub source: String,
    pub key: String,
    pub revision: u64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word"
    )]
    pub label: Option<Label>,
    /// Under version 2, what Read's provenance says of who can read the record, who made it and whom it applies to. A
    /// version 1 binding is sent none, and a result of `host_records` or of `host_references`, which names a record of the
    /// host's own, carries none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub provenance: Option<Attribution>,
}

/// What a Find did with one requested source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceReport {
    pub source: String,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub coverage: Coverage,
}

/// A source's outcome word, carried in `outcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Coverage {
    /// The source's entries, by source, key and revision in their order, are those a ranking of all its served
    /// records visible to the binding in the state searched, beside the other sources' records as the provider
    /// ranked those, gives within the request's limit, with the expiry rule applied before the cut. A label is
    /// taken when the answer is made and is no part of that comparison.
    Complete {
        #[serde(deserialize_with = "word")]
        freshness: Freshness,
    },
    /// The provider does not vouch that its results equal a full read's, for the one reason `gap` names, so
    /// more records may match.
    Partial {
        #[serde(deserialize_with = "word")]
        gap: Gap,
        #[serde(deserialize_with = "word")]
        freshness: Freshness,
    },
    /// Bind's `sources` does not list the source, the build does not serve it or serves it for another operation
    /// than Find, or, for every source, the handle is unknown, no Bind came first or the binding allows no Find.
    Denied,
    /// Decoded also from an outcome word this crate does not know. The typed answer does not tell the two apart, which
    /// matters for the answer's fit, as [`decode_answer`] says.
    #[serde(other)]
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Gap {
    /// The provider reached its scan bound and cannot vouch that its results equal a full read's.
    ScanBound,
    /// The deadline ended the work after at least one page was read.
    Deadline,
    /// A record that was visible to the binding in the state searched and that the scan reached could not be
    /// resolved, a result of that state was left out under the rule of one state, a page after the first failed,
    /// while the store still answered, for another reason than the deadline, or a page that the store cut short left
    /// nothing to read on from.
    ReadInterrupted,
    /// Decoded from a gap word this crate does not know, so the coverage stays partial. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Freshness {
    Current,
    /// Decoded also from a freshness word this crate does not know, which reads as not current.
    #[serde(other)]
    Stale,
}

/// The caution the store serves a record with; a record with no caution carries no label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Label {
    Inferred,
    Outdated,
    /// Decoded also from a label word this crate does not know.
    /// See `label` in `docs/portable-contract.md` for the records it marks.
    #[serde(other)]
    Disputed,
}

/// Read's answer. A line's own bytes decode to it through [`decode_answer`] alone. The derived `Debug` prints the
/// memory's text where the outcome is `content`, so a caller keeps it out of its log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub body: ReadBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReadBody {
    Refused {
        #[serde(
            deserialize_with = "request_refusal",
            serialize_with = "known_request_refusal"
        )]
        refusal: Refusal,
    },
    Answered(ReadOutcome),
}

/// Read's outcome word, carried in `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReadOutcome {
    /// The key is current at the revision the caller holds.
    Content {
        revision: u64,
        content: MemoryContent,
        provenance: Provenance,
    },
    /// Defined by version 2: what a Read that holds `from` is answered where one without it is answered
    /// [`Content`](Self::Content). The pieces of a pair, each from the `next` of the one before it and the first from 0,
    /// are its content, text by text.
    Piece {
        revision: u64,
        /// What of each text lies in the piece, and an empty text where nothing does.
        piece: MemoryContent,
        /// The place at which the next piece begins, which is never the start; `None` in the last.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        next: Option<NonZeroU64>,
        /// The bytes of the record's three texts together.
        length: u64,
        provenance: Provenance,
    },
    /// The memory is current under this key and revision; the key may differ from the one asked for.
    Changed {
        key: String,
        revision: u64,
    },
    Missing,
    Denied,
    /// Decoded also from an outcome word this crate does not know.
    #[serde(other)]
    Unavailable,
}

impl ReadOutcome {
    /// This outcome of a Read as the answer to one that holds `from`: in the place of `content` the piece that begins
    /// there, which takes at most `most` bytes of text on a line, escapes counted, and one character at least where one is
    /// left. A `from` inside a character begins at that character, and one at the end or past it gives three empty texts.
    /// Every other outcome, and each without a `from`, stays as it is.
    #[must_use]
    pub fn from_place(mut self, from: Option<u64>, most: usize) -> Self {
        let (Some(from), Self::Content { content, .. }) = (from, &mut self) else {
            return self;
        };
        let texts = [
            &mut content.category,
            &mut content.summary,
            &mut content.rationale,
        ];
        let whole = texts.each_ref().map(|text| text.as_str()).concat();
        let from = whole.floor_char_boundary(usize::try_from(from).unwrap_or(usize::MAX));
        let mut taken = 0;
        let mut is_past = |(at, character): &(usize, char)| {
            taken += line_bytes(*character);
            *at > 0 && taken > most
        };
        let next = whole[from..].char_indices().find(&mut is_past);
        let to = next.map_or(whole.len(), |(at, _)| from + at);
        let mut place = 0;
        for text in texts {
            let edge = |of: usize| of.saturating_sub(place).min(text.len());
            let piece = text[edge(from)..edge(to)].to_owned();
            place += text.len();
            *text = piece;
        }
        let next = next.and_then(|_| NonZeroU64::new(to as u64));
        self.into_piece(next, whole.len() as u64)
    }

    /// A `content` whose texts are a piece's as that `piece`.
    fn into_piece(self, next: Option<NonZeroU64>, length: u64) -> Self {
        match self {
            Self::Content {
                revision,
                content: piece,
                provenance,
            } => Self::Piece {
                revision,
                piece,
                next,
                length,
                provenance,
            },
            outcome => outcome,
        }
    }
}

/// The bytes that `character` takes in a string on a line, as the encoder writes it.
fn line_bytes(character: char) -> usize {
    match character {
        '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        '\0'..='\u{1f}' => 6,
        _ => character.len_utf8(),
    }
}

/// The answer to a `reach`. A line's own bytes decode to it through [`decode_answer`] alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub body: ReachBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReachBody {
    /// The `reach` maps nothing and does not spend the binding's one `reach`. A word that a `reach` never answers does
    /// not encode.
    Refused {
        #[serde(
            deserialize_with = "reach_refusal",
            serialize_with = "known_reach_refusal"
        )]
        refusal: Refusal,
    },
    Answered {
        outcome: ReachOutcome,
    },
}

/// The outcome word of a `reach`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReachOutcome {
    /// Every entry is mapped, and each alias it named is a source of memory from this answer on, until an `end` names it or
    /// ends the binding.
    Reached,
    /// The binding does not allow this `reach`, which maps nothing; what an earlier one mapped stands.
    Denied,
    /// Decoded from an outcome word this crate does not know: the host takes no alias as mapped, ends the gateway and
    /// binds a new one. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

/// The answer to an `end`. A line's own bytes decode to it through [`decode_answer`] alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub body: EndBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EndBody {
    /// Nothing is ended. A word that an `end` never answers does not encode.
    Refused {
        #[serde(
            deserialize_with = "request_refusal",
            serialize_with = "known_request_refusal"
        )]
        refusal: Refusal,
    },
    Answered {
        outcome: EndOutcome,
    },
}

/// The outcome word of an `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum EndOutcome {
    /// The binding does not reach the source, whatever stood under its name, or, for an `end` without one, is ended.
    Ended,
    /// Nothing is ended: the gateway knows no binding under the handle, the binding is of version 1, or its Bind listed no
    /// `end`, and the answer does not say which. Where the binding still stands, the host ends its gateway.
    Denied,
    /// Decoded from an outcome word this crate does not know: the host drops what it holds under the source or the
    /// handle and ends the gateway. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

/// The answer to a `write`. A line's own bytes decode to it through [`decode_answer`] alone. The derived `Debug` prints
/// the key it names, so a provider keeps it out of its log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WriteAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub body: WriteBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WriteBody {
    /// The `write` takes no effect. A word that a `write` never answers does not encode.
    Refused {
        #[serde(
            deserialize_with = "write_refusal",
            serialize_with = "known_write_refusal"
        )]
        refusal: Refusal,
    },
    Answered(WriteOutcome),
}

/// The outcome word of a `write`, carried in `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
#[non_exhaustive]
pub enum WriteOutcome {
    /// Of `memory`, the write took effect, now or when it was first sent: the new record's first pair, the corrected record's
    /// new pair or the pair that was retired. Of `host_references`, the pair sent is acknowledged: a `refer` leaves the
    /// caller nothing to do, and no reference stood under the key once the provider had judged a `retire`. It does not say that
    /// this send changed anything.
    Written { key: String, revision: u64 },
    /// A `correct`, a `retire` or a `refer` wrote nothing: the record, or the host's reference, is current under this key
    /// and revision. To a `refer` or a `retire` of `host_references` it can name the pair sent: the reference that stands was
    /// handed in at or above the `order` of the `refer`, or above that of the `retire`.
    Changed { key: String, revision: u64 },
    /// A `correct`, a `retire` or a `refer` wrote nothing: a Read of its pair answers `missing`, or no reference stands
    /// under the host's key.
    Missing,
    /// The binding forbids the `write` or was created while memory was off, its workspace is archived, or the provider would
    /// not keep the `refer` as it was sent, or could not name its key again. An earlier `write` with the same `write_id` may
    /// have taken effect.
    Denied,
    /// The write may have taken effect or may still take effect. A caller sends the same `write` of `memory` again to settle
    /// it, in the same store and under the same workspace identity, principal and `write_id`. One of `host_references`, sent
    /// again a bounded number of times, is judged against what stands then and does not settle whether the first send took
    /// effect. A `retire` sent again keeps its `order`, so it takes out no reference handed in above that `order`.
    #[serde(other)]
    Unavailable,
}

/// The answer to a `capture`. A line's own bytes decode to it through [`decode_answer`] alone. The derived `Debug` prints
/// what leased work holds, so a provider keeps it out of its log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub body: CaptureBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CaptureBody {
    /// The `capture` takes no effect. A word that a `capture` never answers does not encode.
    Refused {
        #[serde(
            deserialize_with = "capture_refusal",
            serialize_with = "known_capture_refusal"
        )]
        refusal: Refusal,
    },
    Answered(CaptureOutcome),
}

/// The outcome word of a `capture`, carried in `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
#[non_exhaustive]
pub enum CaptureOutcome {
    /// The offer was acknowledged. The answer does not say which parts were queued or what, if anything, will be kept.
    Accepted,
    /// The provider hands this binding no work now, which says nothing of whether every part was read.
    Idle,
    /// A piece of model work for the host to run.
    Work(LeasedWork),
    /// The `result` ended its lease. The answer says nothing of what was stored or of whether the output could be used.
    Taken,
    /// The `result` names no lease that stands for this workspace, principal and host session, whatever the cause. It takes
    /// no effect.
    Expired,
    /// The binding does not allow the `capture`, or the `source` that a part of its `offer` names, and this one takes no
    /// effect; or capture is turned off. A `result` that is
    /// refused because capture is off stores no output but can end the lease, and a `work` that is can have finished the commit
    /// of an earlier result.
    Denied,
    /// An `offer` may have handed in all of its parts, some or none, and a `result` may have ended its lease. The host sends
    /// the same one again under a new request id, on a binding of the same store, workspace, principal and host session,
    /// where no part takes effect twice for as long as the provider knows it again, and no `result` does. A `work` may have
    /// given out a lease, which stands until it ends. An `offer` sent again on a binding that has answered `reached` states
    /// the `source` of each part of `assistant`. Decoded also from an outcome word this crate does not know.
    #[serde(other)]
    Unavailable,
}

/// A piece of model work under a lease. The host runs it on a model of its own and hands the model's text, or why there is
/// none, back in a
/// `result`. `system` and `prompt` are for that model alone, and hold untrusted text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeasedWork {
    /// The name of this lease, new with every lease.
    pub work_id: String,
    pub system: String,
    pub prompt: String,
    /// At least 1. The contract sets no most; this crate reads none past `u64`, and an answer that states one is no answer.
    pub max_output_tokens: u64,
    /// The milliseconds from the answer behind which the lease has ended. It can end sooner. Read as far as the tokens are.
    pub lease_ms: u64,
}

/// A memory's text as the provider answers it and as a `write` sends it: words of whoever wrote the memory, and so
/// untrusted. The derived `Debug` prints it, so a provider keeps it out of its log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryContent {
    pub category: String,
    pub summary: String,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// The kind of writer that recorded the memory, as the writer named it.
    pub source_kind: String,
    /// The lineage name the writer chose.
    pub lineage: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word"
    )]
    pub label: Option<Label>,
    #[serde(deserialize_with = "word")]
    pub scope: Scope,
    /// As [`Attribution::author`].
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub author: Option<String>,
    /// As [`Attribution::applies_to`].
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub applies_to: Option<String>,
}

/// Three stored values of a record, each answered as stored and none derived from another. Neither `author` nor
/// `applies_to` decides who finds or reads the record. Both are names as they were stored, unmasked, and the `Debug` form
/// prints them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribution {
    #[serde(deserialize_with = "word")]
    pub scope: Scope,
    /// The principal in whose name the revision was written; absent where none was named, and under version 1.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub author: Option<String>,
    /// The one principal the record applies to; absent where the store names none, and under version 1.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub applies_to: Option<String>,
}

impl Provenance {
    /// The three values that a version 2 Find's result gives of the same record.
    pub fn attribution(&self) -> Attribution {
        Attribution {
            scope: self.scope,
            author: self.author.clone(),
            applies_to: self.applies_to.clone(),
        }
    }
}

impl Attribution {
    /// What Read's provenance says of each record on a version 1 binding, and of a workspace's record for which the store
    /// holds neither name.
    pub const WORKSPACE: Self = Self {
        scope: Scope::Workspace,
        author: None,
        applies_to: None,
    };
}

/// Who finds and reads a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Scope {
    /// The workspace whose memory the record's source is, shared by every principal bound to it.
    Workspace,
    /// Version 2's word: the binding's principal alone finds and reads the record.
    Principal,
    /// Decoded from a scope word this crate does not know; the caller shares the record no further than the
    /// binding. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

/// Keeps each entry of a list that decodes and drops every other entry.
fn known<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Value>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}

/// Decodes a word only from a JSON string, so that no other value reads as a word; serde would read `{"w":null}`
/// as the word `w`. An optional word decodes the same way, so a present `null` is no word either.
fn word<'de, D: Deserializer<'de>, T: DeserializeOwned>(deserializer: D) -> Result<T, D::Error> {
    let word = String::deserialize(deserializer)?;
    serde_json::from_value(Value::String(word)).map_err(D::Error::custom)
}

fn bind_refusal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Refusal, D::Error> {
    word(deserializer).map(of_bind)
}

fn request_refusal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Refusal, D::Error> {
    word(deserializer).map(of_request)
}

fn reach_refusal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Refusal, D::Error> {
    word(deserializer).map(of_reach)
}

fn write_refusal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Refusal, D::Error> {
    word(deserializer).map(of_write)
}

fn capture_refusal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Refusal, D::Error> {
    word(deserializer).map(of_capture)
}

/// A refusal word as Bind reads it: the words of a `write` and of a `capture` read as one this crate does not know.
fn of_bind(refusal: Refusal) -> Refusal {
    match refusal {
        Refusal::AlreadyBound | Refusal::UnsupportedVersion => refusal,
        _ => of_reach(refusal),
    }
}

/// A refusal word as `write` reads it: `malformed_request` and its own two, and every other as one this crate does not
/// know.
fn of_write(refusal: Refusal) -> Refusal {
    match refusal {
        Refusal::MalformedRequest | Refusal::WriteIdReused | Refusal::RecordProtected => refusal,
        _ => Refusal::Unrecognized,
    }
}

/// A refusal word as `capture` reads it: `malformed_request` and its own one, and every other as one this crate does not
/// know.
fn of_capture(refusal: Refusal) -> Refusal {
    match refusal {
        Refusal::MalformedRequest | Refusal::UnsupportedUse => refusal,
        _ => Refusal::Unrecognized,
    }
}

/// A refusal word as `reach` reads it: the two words of Bind that a `reach` never answers, and those of a `write` and of a
/// `capture`, read as one this crate does not know. A word added to [`Refusal`] does not build here until it is placed.
fn of_reach(refusal: Refusal) -> Refusal {
    match refusal {
        Refusal::MalformedRequest
        | Refusal::DirectoryUnresolved
        | Refusal::ReservedPathPresent
        | Refusal::DaemonUnreachable
        | Refusal::DaemonBusy => refusal,
        Refusal::AlreadyBound
        | Refusal::UnsupportedVersion
        | Refusal::WriteIdReused
        | Refusal::RecordProtected
        | Refusal::UnsupportedUse
        | Refusal::Unrecognized => Refusal::Unrecognized,
    }
}

/// Encodes a refusal word that a `reach` answers, and fails for every other as for [`Refusal::Unrecognized`].
fn known_reach_refusal<S: Serializer>(refusal: &Refusal, serializer: S) -> Result<S::Ok, S::Error> {
    of_reach(*refusal).serialize(serializer)
}

/// The serializer returns an error for refusal words outside Bind's refusal set.
fn known_bind_refusal<S: Serializer>(refusal: &Refusal, serializer: S) -> Result<S::Ok, S::Error> {
    of_bind(*refusal).serialize(serializer)
}

fn known_request_refusal<S: Serializer>(
    refusal: &Refusal,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    of_request(*refusal).serialize(serializer)
}

/// Encodes a refusal word that a `write` answers, and fails for every other as [`known_reach_refusal`] does.
fn known_write_refusal<S: Serializer>(refusal: &Refusal, serializer: S) -> Result<S::Ok, S::Error> {
    of_write(*refusal).serialize(serializer)
}

/// Encodes a refusal word that a `capture` answers, and fails for every other as [`known_reach_refusal`] does.
fn known_capture_refusal<S: Serializer>(
    refusal: &Refusal,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    of_capture(*refusal).serialize(serializer)
}

/// A refusal word as Find, Read and `end` read it: every word but `malformed_request` reads as one this crate does not
/// know.
fn of_request(refusal: Refusal) -> Refusal {
    match refusal {
        Refusal::MalformedRequest => refusal,
        _ => Refusal::Unrecognized,
    }
}

/// Keeps each string of a list that is a known word and drops every other entry.
fn known_words<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Value>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter(Value::is_string)
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}

/// Decodes an object tagged by `outcome` after reading an `outcome` that is not a string as `unavailable`: serde
/// would read a number as the index of a variant of [`Coverage`], [`ReadOutcome`], [`WriteOutcome`] or
/// [`CaptureOutcome`], and refuse it for [`ReachOutcome`] and [`EndOutcome`]. These two define no `unavailable`, so there
/// it reads as their `Unrecognized`.
fn outcome_word<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<T, D::Error> {
    let mut object = Map::<String, Value>::deserialize(deserializer)?;
    if let Some(outcome) = object.get_mut("outcome")
        && !outcome.is_string()
    {
        *outcome = Value::from("unavailable");
    }
    serde_json::from_value(Value::Object(object)).map_err(D::Error::custom)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The body readers spell the outcome words of `Coverage`, `ReadOutcome`, `WriteOutcome` and `CaptureOutcome` a second
    /// time, beside the derives that encode them. A variant added to one of these enums does not build here until a match
    /// below names it; the
    /// match builds with no sample, so its sample is added to the list beside it by hand, and that sample fails
    /// until the reader spells its word as the derive does.
    #[test]
    fn every_outcome_a_provider_encodes_decodes_back() {
        let coverages = [
            Coverage::Complete {
                freshness: Freshness::Current,
            },
            Coverage::Partial {
                gap: Gap::Deadline,
                freshness: Freshness::Stale,
            },
            Coverage::Denied,
            Coverage::Unavailable,
        ];
        for coverage in coverages {
            match coverage {
                Coverage::Complete { .. }
                | Coverage::Partial { .. }
                | Coverage::Denied
                | Coverage::Unavailable => {}
            }
            let answer = FindAnswer {
                request_id: Some("r-1".to_owned()),
                body: FindBody::Found {
                    results: vec![],
                    sources: vec![SourceReport {
                        source: "memory".to_owned(),
                        coverage,
                    }],
                },
            };
            let line = serde_json::to_string(&answer).unwrap();
            assert_eq!(decode_answer(line.as_bytes()), Some(answer), "{line}");
        }
        let text = || "t".to_owned();
        let outcomes = [
            ReadOutcome::Content {
                revision: 1,
                content: MemoryContent {
                    category: text(),
                    summary: text(),
                    rationale: text(),
                },
                provenance: Provenance {
                    source_kind: text(),
                    lineage: text(),
                    label: None,
                    scope: Scope::Principal,
                    author: Some(text()),
                    applies_to: Some(text()),
                },
            },
            ReadOutcome::Piece {
                revision: 1,
                piece: MemoryContent {
                    category: String::new(),
                    summary: text(),
                    rationale: text(),
                },
                next: NonZeroU64::new(2),
                length: 3,
                provenance: Provenance {
                    source_kind: text(),
                    lineage: text(),
                    label: None,
                    scope: Scope::Workspace,
                    author: None,
                    applies_to: None,
                },
            },
            ReadOutcome::Changed {
                key: text(),
                revision: 2,
            },
            ReadOutcome::Missing,
            ReadOutcome::Denied,
            ReadOutcome::Unavailable,
        ];
        for outcome in outcomes {
            match outcome {
                ReadOutcome::Content { .. }
                | ReadOutcome::Piece { .. }
                | ReadOutcome::Changed { .. }
                | ReadOutcome::Missing
                | ReadOutcome::Denied
                | ReadOutcome::Unavailable => {}
            }
            let answer = ReadAnswer {
                request_id: Some("r-1".to_owned()),
                body: ReadBody::Answered(outcome),
            };
            let line = serde_json::to_string(&answer).unwrap();
            assert_eq!(decode_answer(line.as_bytes()), Some(answer), "{line}");
        }
        let (key, revision) = (text(), 1);
        let outcomes = [
            WriteOutcome::Written {
                key: key.clone(),
                revision,
            },
            WriteOutcome::Changed { key, revision },
            WriteOutcome::Missing,
            WriteOutcome::Denied,
            WriteOutcome::Unavailable,
        ];
        for outcome in outcomes {
            match outcome {
                WriteOutcome::Written { .. }
                | WriteOutcome::Changed { .. }
                | WriteOutcome::Missing
                | WriteOutcome::Denied
                | WriteOutcome::Unavailable => {}
            }
            let answer = WriteAnswer {
                request_id: Some("w-1".to_owned()),
                body: WriteBody::Answered(outcome),
            };
            let line = serde_json::to_string(&answer).unwrap();
            assert_eq!(decode_answer(line.as_bytes()), Some(answer), "{line}");
        }
        let work = LeasedWork {
            work_id: text(),
            system: text(),
            prompt: text(),
            max_output_tokens: 1,
            lease_ms: 2,
        };
        let outcomes = [
            CaptureOutcome::Accepted,
            CaptureOutcome::Idle,
            CaptureOutcome::Work(work),
            CaptureOutcome::Taken,
            CaptureOutcome::Expired,
            CaptureOutcome::Denied,
            CaptureOutcome::Unavailable,
        ];
        for outcome in outcomes {
            match outcome {
                CaptureOutcome::Accepted
                | CaptureOutcome::Idle
                | CaptureOutcome::Work(_)
                | CaptureOutcome::Taken
                | CaptureOutcome::Expired
                | CaptureOutcome::Denied
                | CaptureOutcome::Unavailable => {}
            }
            let answer = CaptureAnswer {
                request_id: Some("c-1".to_owned()),
                body: CaptureBody::Answered(outcome),
            };
            let line = serde_json::to_string(&answer).unwrap();
            assert_eq!(decode_answer(line.as_bytes()), Some(answer), "{line}");
        }
    }
}
