// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Proptest `Arbitrary` implementations for quick-junit types.
//!
//! These implementations enable property-based testing of serialization and deserialization.

use crate::{
    FlakyOrRerun, NonSuccessKind, NonSuccessReruns, Property, Report, ReportUuid, Rfc3339Timestamp,
    TestCase, TestCaseStatus, TestRerun, TestSuite, XmlString,
};
use jiff::{Timestamp, tz::Offset};
use proptest::{
    arbitrary::Arbitrary,
    collection, option,
    prelude::*,
    strategy::{BoxedStrategy, Map, Strategy},
};
use std::time::Duration;

impl Arbitrary for XmlString {
    type Parameters = <String as Arbitrary>::Parameters;
    type Strategy = Map<<String as Arbitrary>::Strategy, fn(String) -> XmlString>;

    fn arbitrary_with(args: Self::Parameters) -> Self::Strategy {
        String::arbitrary_with(args).prop_map(|s| {
            // Strip leading and trailing whitespace since XML isn't intended to
            // preserve that.
            XmlString::new(s.trim())
        })
    }
}

pub(crate) fn text_node_strategy() -> impl Strategy<Value = XmlString> {
    any::<XmlString>().prop_filter("Non-empty string", |s| !s.is_empty())
}

/// Strategy for generating realistic test case names like "module::submodule::test_name"
pub(crate) fn test_name_strategy() -> impl Strategy<Value = XmlString> {
    // Generate alphanumeric identifier
    let ident = "[a-z][a-z0-9_]{0,15}";

    // Generate 1-4 segments joined by ::
    collection::vec(ident, 1..=4).prop_map(|segments| XmlString::new(segments.join("::")))
}

/// Strategy for generating valid XML attribute names (alphanumeric, no special chars)
pub(crate) fn xml_attr_name_strategy() -> impl Strategy<Value = XmlString> {
    // XML attribute names: must start with letter or underscore, followed by letters, digits, hyphens, underscores, or periods
    "[a-zA-Z_][a-zA-Z0-9_.-]{0,15}".prop_map(XmlString::new)
}

/// A strategy for timestamps in XML round-trip tests.
///
/// The strategy generates timestamps with millisecond precision because the XML
/// `timestamp` attribute is written with exactly three fractional digits.
pub(crate) fn timestamp_strategy() -> impl Strategy<Value = Rfc3339Timestamp> {
    // Generate timestamps within a reasonable range (2000-2100)
    // to avoid edge cases with very old or very future dates
    // offset_minutes represents every offset that RFC 3339 can express, which
    // is any whole number of minutes less than a day (1440 minutes) from UTC.
    (946684800i64..4102444800i64, 0i32..1000, -1439i32..=1439i32).prop_map(
        |(secs, millis, offset_minutes)| {
            let offset = Offset::from_seconds(offset_minutes * 60).expect("offset is within a day");
            let timestamp = Timestamp::new(secs, millis * 1_000_000)
                .expect("timestamp is between 2000 and 2100");
            Rfc3339Timestamp::new(timestamp, offset)
                .expect("offset and year are RFC 3339-compatible")
        },
    )
}

/// Strategy for generating arbitrary Duration
pub(crate) fn duration_strategy() -> impl Strategy<Value = Duration> {
    // Generate durations up to 1 hour, in milliseconds to avoid precision issues
    (0u64..3_600_000u64).prop_map(Duration::from_millis)
}

/// Strategy for generating an IndexMap with XML attribute names as keys
pub(crate) fn xml_attr_index_map_strategy()
-> impl Strategy<Value = indexmap::IndexMap<XmlString, XmlString>> {
    collection::hash_map(xml_attr_name_strategy(), any::<XmlString>(), 0..3)
        .prop_map(|hm| hm.into_iter().collect())
}

impl Arbitrary for NonSuccessReruns {
    type Parameters = ();
    type Strategy = BoxedStrategy<Self>;

    fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
        (
            any::<FlakyOrRerun>(),
            collection::vec(any::<TestRerun>(), 0..5),
        )
            .prop_map(|(kind, runs)| {
                // Normalize: empty runs always use Rerun, since the kind is
                // unobservable in serialized XML when there are no elements.
                let kind = if runs.is_empty() {
                    FlakyOrRerun::Rerun
                } else {
                    kind
                };
                NonSuccessReruns { kind, runs }
            })
            .boxed()
    }
}

fn test_suite_children_strategy() -> impl Strategy<
    Value = (
        Vec<TestCase>,
        Vec<Property>,
        Option<XmlString>,
        Option<XmlString>,
    ),
> {
    prop_oneof![
        // Weight the fully-childless case with some probability so that
        // roundtrip proptests reliably exercise self-closing <testsuite/>
        // serialization and its is_empty parse path.
        1 => Just((Vec::new(), Vec::new(), None, None)),
        7 => (
            collection::vec(any::<TestCase>(), 0..10),
            collection::vec(any::<Property>(), 0..5),
            any::<Option<XmlString>>(),
            any::<Option<XmlString>>(),
        ),
    ]
}

impl Arbitrary for TestSuite {
    type Parameters = ();
    type Strategy = BoxedStrategy<Self>;

    fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
        (
            test_name_strategy(),
            option::of(timestamp_strategy()),
            option::of(duration_strategy()),
            option::of(0..=1000usize),
            test_suite_children_strategy(),
            collection::hash_map(xml_attr_name_strategy(), any::<XmlString>(), 0..5),
        )
            .prop_map(
                |(
                    name,
                    timestamp,
                    time,
                    disabled,
                    (test_cases, properties, system_out, system_err),
                    extra,
                )| {
                    // Compute counts from test_cases
                    let tests = test_cases.len();
                    let mut failures = 0;
                    let mut errors = 0;
                    let mut skipped = 0;

                    for test_case in &test_cases {
                        match &test_case.status {
                            TestCaseStatus::Success { .. } => {}
                            TestCaseStatus::NonSuccess { kind, .. } => match kind {
                                NonSuccessKind::Failure => failures += 1,
                                NonSuccessKind::Error => errors += 1,
                            },
                            TestCaseStatus::Skipped { .. } => skipped += 1,
                        }
                    }

                    TestSuite {
                        name,
                        tests,
                        skipped,
                        disabled,
                        errors,
                        failures,
                        timestamp,
                        time,
                        test_cases,
                        properties,
                        system_out,
                        system_err,
                        extra: extra.into_iter().collect(),
                    }
                },
            )
            .boxed()
    }
}

impl Arbitrary for Report {
    type Parameters = ();
    type Strategy = BoxedStrategy<Self>;

    fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
        (
            option::of(test_name_strategy()),
            any::<Option<ReportUuid>>(),
            option::of(timestamp_strategy()),
            option::of(duration_strategy()),
            collection::vec(any::<TestSuite>(), 0..5),
        )
            .prop_map(|(name, uuid, timestamp, time, test_suites)| {
                // Compute counts from test_suites
                let tests = test_suites.iter().map(|ts| ts.tests).sum();
                let failures = test_suites.iter().map(|ts| ts.failures).sum();
                let errors = test_suites.iter().map(|ts| ts.errors).sum();
                let skipped = test_suites.iter().map(|ts| ts.skipped).sum();

                // Mirror add_test_suite disabled aggregation (None if all
                // suites None, otherwise Some of sum of present values).
                let disabled = if test_suites.iter().all(|ts| ts.disabled.is_none()) {
                    None
                } else {
                    Some(test_suites.iter().filter_map(|ts| ts.disabled).sum())
                };

                Report {
                    name,
                    uuid,
                    timestamp,
                    time,
                    tests,
                    failures,
                    errors,
                    skipped,
                    disabled,
                    test_suites,
                }
            })
            .boxed()
    }
}
