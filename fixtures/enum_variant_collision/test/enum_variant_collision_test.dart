import 'package:test/test.dart';
import '../enum_variant_collision.dart';

void main() {
  test('record collision, looping past a second-order clash, round-trips', () {
    // `Field` -> base `FieldCondition` (record) -> `FieldConditionVariant`
    // (also a record) -> `FieldConditionVariant2`. Round-trips through both the
    // variant class's lower/write and the FfiConverter's `read` dispatch.
    final c = FieldConditionVariant2(FieldCondition(key: "k"));
    final out = roundtripCondition(c: c);
    expect(out, isA<FieldConditionVariant2>());
    expect((out as FieldConditionVariant2).condition.key, "k");
  });

  test('collision with an enum type is disambiguated (enum branch of reserved set)', () {
    // `Kind` -> base `KindCondition` (a flat enum) -> `KindConditionVariant`.
    final c = KindConditionVariant(KindCondition.a);
    final out = roundtripCondition(c: c);
    expect(out, isA<KindConditionVariant>());
    expect((out as KindConditionVariant).kind, KindCondition.a);
  });

  test('non-colliding variant is unaffected', () {
    final out = roundtripCondition(c: PlainCondition(42));
    expect((out as PlainCondition).value, 42);
  });

  Matcher probeException<T>(String message) =>
      isA<T>().having((e) => (e as ProbeException).message, 'message', message);

  test('flat error variants that name one class get distinct classes', () {
    expect(
      () => probe(variant: 0),
      throwsA(probeException<TimeoutExceptionProbeException>('timeout error')),
    );
    expect(
      () => probe(variant: 1),
      throwsA(
        probeException<TimeoutExceptionProbeExceptionVariant>(
          'timeout exception',
        ),
      ),
    );
  });

  test('a switch over a flat error\'s classes is exhaustive', () {
    // Compiles only because the base class is sealed.
    String describe(ProbeException e) => switch (e) {
      TimeoutExceptionProbeException() => 'timeout error',
      TimeoutExceptionProbeExceptionVariant() => 'timeout exception',
      FailedProbeExceptionVariant() => 'failed',
    };
    expect(
      () => probe(variant: 2),
      throwsA(predicate<ProbeException>((e) => describe(e) == 'failed')),
    );
  });

  test('a flat error variant clashing with a custom type is disambiguated', () {
    expect(
      () => probe(variant: 2),
      throwsA(probeException<FailedProbeExceptionVariant>('failed')),
    );
    expect(echoFailedProbe(value: 'kept'), 'kept');
  });

  test('rich error variants that name one class get distinct classes', () {
    expect(
      () => richProbe(variant: 0),
      throwsA(
        isA<TimeoutExceptionRichProbeException>().having(
          (e) => e.code,
          'code',
          1,
        ),
      ),
    );
    expect(
      () => richProbe(variant: 1),
      throwsA(
        isA<TimeoutExceptionRichProbeExceptionVariant>().having(
          (e) => e.code,
          'code',
          2,
        ),
      ),
    );
  });

  test('variants of two enums that name one class get distinct classes', () {
    final event = roundtripEvent(e: ChannelNodeEvent(1));
    expect((event as ChannelNodeEvent).id, 1);
    final nodeEvent = roundtripNodeEvent(e: ChannelNodeEventVariant(2));
    expect((nodeEvent as ChannelNodeEventVariant).id, 2);
  });
}
