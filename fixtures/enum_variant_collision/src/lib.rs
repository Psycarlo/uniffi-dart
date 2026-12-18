// Regression fixture: the Dart class of a data-carrying enum variant, or of a
// flat error variant, is named `{Variant}{Enum}`. When that equals another
// top-level name, the generator used to emit two same-named declarations — a
// Dart compile error. The generator now disambiguates the variant class with a
// `Variant` suffix, looping past any further collision, against every top-level
// name in the file: types (records, enums, objects, callback interfaces), custom
// types' typedefs, and the classes of other variants, of this enum or another.

#[derive(uniffi::Record, Clone, PartialEq, Debug)]
pub struct FieldCondition {
    key: String,
}

// Forces a SECOND-ORDER collision: the `Field` variant's base name
// `FieldCondition` clashes with the record above, so it is suffixed to
// `FieldConditionVariant` — which clashes with THIS record, so the generator must
// keep going (`FieldConditionVariant2`). A one-shot suffix would emit a duplicate.
#[derive(uniffi::Record, Clone, PartialEq, Debug)]
pub struct FieldConditionVariant {
    note: String,
}

// A flat enum whose name equals the `Kind` variant's `{Kind}{Condition}` class,
// exercising the enum branch of the reserved-name set.
#[derive(uniffi::Enum, PartialEq, Debug)]
pub enum KindCondition {
    A,
    B,
}

#[derive(uniffi::Enum, PartialEq, Debug)]
pub enum Condition {
    Field { condition: FieldCondition },
    Kind { kind: KindCondition },
    Plain { value: i32 },
}

#[uniffi::export]
pub fn roundtrip_condition(c: Condition) -> Condition {
    c
}

// The `Error` suffix of a name becomes `Exception` in Dart, so the variants
// `TimeoutError` and `TimeoutException` both name the class
// `TimeoutExceptionProbeException`: the second takes the suffix. `Failed`
// makes `FailedProbeException`, which is the custom type below.
#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum ProbeError {
    TimeoutError,
    TimeoutException,
    Failed,
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ProbeError::TimeoutError => "timeout error",
            ProbeError::TimeoutException => "timeout exception",
            ProbeError::Failed => "failed",
        })
    }
}

#[uniffi::export]
pub fn probe(variant: u8) -> Result<(), ProbeError> {
    Err(match variant {
        0 => ProbeError::TimeoutError,
        1 => ProbeError::TimeoutException,
        _ => ProbeError::Failed,
    })
}

// The same sibling clash in an error with fields.
#[derive(Debug, uniffi::Error)]
pub enum RichProbeError {
    TimeoutError { code: i32 },
    TimeoutException { code: i32 },
}

impl std::fmt::Display for RichProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[uniffi::export]
pub fn rich_probe(variant: u8) -> Result<(), RichProbeError> {
    Err(match variant {
        0 => RichProbeError::TimeoutError { code: 1 },
        _ => RichProbeError::TimeoutException { code: 2 },
    })
}

// A custom type is a top-level `typedef`, so it clashes with a variant class
// of the same name.
pub struct FailedProbeException(pub String);
uniffi::custom_newtype!(FailedProbeException, String);

#[uniffi::export]
pub fn echo_failed_probe(value: FailedProbeException) -> FailedProbeException {
    value
}

// Variants of two enums can make one name: `Event::ChannelNode` and
// `NodeEvent::Channel` are both `ChannelNodeEvent`.
#[derive(uniffi::Enum, PartialEq, Debug)]
pub enum Event {
    ChannelNode { id: i32 },
}

#[derive(uniffi::Enum, PartialEq, Debug)]
pub enum NodeEvent {
    Channel { id: i32 },
}

#[uniffi::export]
pub fn roundtrip_event(e: Event) -> Event {
    e
}

#[uniffi::export]
pub fn roundtrip_node_event(e: NodeEvent) -> NodeEvent {
    e
}

uniffi::include_scaffolding!("api");
