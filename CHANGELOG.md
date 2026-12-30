# Changelog

<!-- next-header -->
## Unreleased - ReleaseDate

## [0.10.0] - 2026-12-30

### Changed

- [`quick-xml`](https://docs.rs/quick-xml) is no longer part of quick-junit's public API, so future breaking changes to quick-xml will not require a breaking change to this crate.

  * The `XmlError`, `AttrError`, and `EscapeError` variants of `DeserializeErrorKind` now contain the new opaque types `XmlError`, `XmlAttrError`, and `XmlEscapeError`.
  * `SerializeError` and `DeserializeErrorKind` no longer implement `From` for quick-xml's error types.
- The error messages for the `ParseIntError`, `ParseFloatError`, `ParseUuidError`, `AttrError`, and `EscapeError` variants of `DeserializeErrorKind` no longer include the message of the underlying error. It is still available through `source()`. Previously, code that printed the whole chain of sources showed it twice.
- I/O errors that occur while reading a report are now reported as `DeserializeErrorKind::IoError`. Previously, they were reported as `DeserializeErrorKind::XmlError`.
- Reports with invalid UTF-8 anywhere are now rejected. Previously, invalid UTF-8 was accepted in parts of the report that quick-junit ignores, such as comments and unknown attributes.

  If a tag contains invalid UTF-8, the path in the error is now that of the parent element. For example, for an invalid `name` on a `<testsuite>`, the path is now `testsuites` rather than `testsuites/testsuite[0]/@name`.
- The character references `&#xFFFE;` and `&#xFFFF;`, and attributes without a name such as `<testsuite ="value">`, are now rejected. Neither is allowed in XML.
- Newlines in attribute values, such as in a multi-line failure `message`, are now serialized as `&#10;`. Previously, they were written as literal newlines, which XML parsers that follow the specification turn into spaces.
- Internal dependency update: `quick-xml` updated to 0.43.0. In 0.41.0, a crafted report could still make the check for duplicate attributes take quadratic time. This version prevents that.
- MSRV updated to Rust 1.86.

## [0.9.1] - 2026-12-30

### Fixed

- Self-closing elements inside a failure, error, or other status element, such as `<failure><system-out/></failure>`, are now deserialized correctly. Previously, quick-junit read past the self-closing element in search of a closing tag. If a later test case had a matching closing tag, test cases could be silently dropped. Otherwise, the report was rejected.

- Properties written with a closing tag, such as `<property name="key" value="value"></property>`, are now deserialized. Previously, they were silently dropped.

  As part of this fix, a property without a `value` attribute, such as `<property name="key">value</property>`, is now rejected with a missing attribute error. Self-closing properties without a `value` were already rejected.

- Character references such as `&#13;` in element text are now deserialized, rather than rejected as unrecognized entities. Thanks [TrapsterDK](https://github.com/TrapsterDK) for your first contribution!

## [0.9.0] - 2026-12-17

### Changed

- quick-junit now uses [`jiff`](https://docs.rs/jiff) for timestamps (via the [`rfc3339-jiff`](https://docs.rs/rfc3339-jiff) crate) rather than the now-deprecated [`chrono`](https://docs.rs/chrono).
- MSRV updated to Rust 1.85.

## [0.8.0] - 2026-09-10

### Changed

- `Report::name` is now an `Option<XmlString>` rather than an `XmlString`. 

  Many tools, most notably Python's [junit-xml](https://pypi.org/project/junit-xml/), emit a `<testsuites>` element without a `name` attribute, and the Jenkins [junit-10 schema](https://github.com/jenkinsci/xunit-plugin/blob/master/src/main/resources/org/jenkinsci/plugins/xunit/types/model/xsd/junit-10.xsd) doesn't require one either. Previously, quick-junit rejected such reports with a missing attribute error. With this change:

  * Reports without a `name` now deserialize with `name` set to `None`.
  * Serializing a report with `name: None` omits the attribute.

  `Report::new` continues to require a name; use the new `Report::unnamed` constructor to build a report without one.

  Thanks [nikstur](https://github.com/nikstur) for your first contribution!

## [0.7.0] - 2026-07-20

### Changed

#### Skipped test counts

Skipped test counts are now reported via the `skipped` attribute rather than `disabled`. For `<testsuite>`, `skipped` matches the [llg schema](https://llg.cubic.org/docs/junit/) and the Jenkins [junit-10 schema](https://github.com/jenkinsci/xunit-plugin/blob/master/src/main/resources/org/jenkinsci/plugins/xunit/types/model/xsd/junit-10.xsd), as well as pytest and Maven Surefire.

- Each `<testsuite>` now emits `skipped="N"`, and the root `<testsuites>` element now emits an aggregated `skipped="N"` count. Previously the root didn't carry a skip count at all.
- Root-level `skipped` is a quick-junit extension. It follows the modern JUnit convention (as documented, for example, by [testmoapp/junitxml](https://github.com/testmoapp/junitxml)) and is similar to quick-junit's existing extensions such as `uuid`.
- `TestSuite`'s `disabled` field has been renamed to `skipped`.
- `Report` gains new public `skipped` and `disabled` fields, and `Report::add_test_suite` now aggregates skip counts into `Report::skipped`.

`disabled` is now modeled as a separate optional count on both `Report` and `TestSuite`, distinct from `skipped`. (`disabled` is intended to count tests that are disabled by design, such as googletest's `DISABLED_`-prefixed tests. Note, however, that quick-junit doesn't have a notion of disabled tests at the moment.)

#### Other changes

- `Report` is now `#[non_exhaustive]`, consistent with `TestSuite` and `TestCase`. Construct it via `Report::new` and then assign fields, so that future field additions are non-breaking.
- Childless `<testsuite>` and `<testcase>` elements are now serialized as self-closing tags (for example, `<testcase name="my-test"/>` rather than `<testcase name="my-test"></testcase>`). The output is semantically identical XML, only more compact and idiomatic. The deserializer already accepted these self-closing forms, so serializing them means round-trip tests now cover those parse paths.

## [0.6.1] - 2026-07-02

### Updated

Internal dependency update: `quick-xml` updated to 0.41.0. This resolves the following deserialize-time denial of service issues:

- [RUSTSEC-2026-0194](https://rustsec.org/advisories/RUSTSEC-2026-0194)
- [RUSTSEC-2026-0195](https://rustsec.org/advisories/RUSTSEC-2026-0195)

## [0.6.0] - 2026-03-13

### Changed

- `TestCaseStatus::NonSuccess`'s `reruns` field is now a `NonSuccessReruns` struct. `NonSuccessReruns` bundles the list of reruns with a `FlakyOrRerun` kind that controls whether they are serialized as `<flakyFailure>`/`<flakyError>` or `<rerunFailure>`/`<rerunError>`. This enables representing tests that both failed *and* exhibited flaky behavior, as permitted by the [JUnit XSD](https://llg.cubic.org/docs/junit/) and as supported by an upcoming version of cargo-nextest.
- The deserializer now handles all valid combinations of main status and rerun/flaky elements, modeled as a decision table, and errors out on unrepresentable combinations such as both `flakyFailure` and `rerunFailure` being present.
- MSRV updated to Rust 1.79.

## [0.5.2] - 2025-11-10

### Added

- A long-requested feature: deserialization support for reports! The new deserializer has undergone fuzzing and property-based testing, and it is known to work with JUnit reports generated by quick-junit. The deserializer should work with JUnit reports generated by other tools as well. If it doesn't, fixes are welcome.
- The new `proptest` feature allows for generation of arbitrary `Report`s.

### Updated

Internal dependency update: `quick-xml` updated to 0.38.3.

## [0.5.1] - 2024-11-18

### Updated

Internal dependency update: `quick-xml` updated to 0.37.1.

## [0.5.0] - 2024-09-01

### Changed

- The `Output` type, which strips invalid XML characters from a string, has been renamed to
  `XmlString`.
- All internal storage now uses `XmlString` rather than `String`.

## [0.4.0] - 2024-04-18

### Changed

- Use newtype-uuid for the report UUID.

## [0.3.6] - 2024-04-08

- Updated repository to [https://github.com/nextest-rs/quick-junit](https://github.com/nextest-rs/quick-junit).

## [0.3.5] - 2023-10-27

### Fixed

- Corrected the `rust-version` field in `Cargo.toml` to `1.70`.

### Changed

- The `chrono` dependency no longer imports the `clock` feature. This helps cut down on the dependency tree. Thanks [@littledivy](https://github.com/littledivy) for your first contribution!

## [0.3.4] - 2023-10-22

### Fixed

- `Output::new` now strips ANSI escapes as well. Thanks [@MaienM](https://github.com/MaienM) for your first contribution!

### Changed

- Internal dependency update: `quick-xml` updated to 0.31.0.
- MSRV updated to Rust 1.70.

## [0.3.3] - 2023-06-07

### Added

- `TestCase` now has an extra `properties` section and an `add_property` method, similar to `TestSuite`. Thanks [@skycoop](https://github.com/skycoop) for your first contribution!

### Changed

- Internal dependency update: quick-xml updated to 0.29.0.
- MSRV updated to Rust 1.66.

## [0.3.2] - 2022-11-23

### Changed

- Internal dependency update: quick-xml updated to 0.26.0.
- MSRV updated to Rust 1.62.

## [0.3.1] - 2022-11-23

(This version was not published due to a code issue.)

## [0.3.0] - 2022-07-27

### Added

- `Report` contains a new `uuid` field with a unique identifier for a particular run. This is an extension to the JUnit spec.

## [0.2.0] - 2022-06-21

### Changed

- quick-xml updated to 0.23.0.
- The error type is now defined by quick-junit, so that future breaking changes to quick-xml will not necessitate a breaking change to this crate.
- MSRV bumped to Rust 1.59.

## [0.1.5] - 2022-02-14

### Changed

- Lower MSRV to Rust 1.54.

## [0.1.4] - 2022-02-07

### Fixed

- In readme, fix link to cargo-nextest.

### Changed

- Update repository location.

## [0.1.3] - 2022-01-29

- In the readme, replace Markdown checkboxes with Unicode ✅ to make them render properly on
  crates.io.

## [0.1.2] - 2022-01-29

- Expand readme.
- Add keywords and categories.

## [0.1.1] - 2022-01-28

- Fix repository field in Cargo.toml.

## [0.1.0] - 2022-01-28

- Initial version.

<!-- next-url -->
[0.10.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.10.0
[0.9.1]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.9.1
[0.9.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.9.0
[0.8.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.8.0
[0.7.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.7.0
[0.6.1]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.6.1
[0.6.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.6.0
[0.5.2]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.5.2
[0.5.1]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.5.1
[0.5.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.5.0
[0.4.0]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.4.0
[0.3.6]: https://github.com/nextest-rs/quick-junit/releases/tag/quick-junit-0.3.6
[0.3.5]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.3.5
[0.3.4]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.3.4
[0.3.3]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.3.3
[0.3.2]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.3.2
[0.3.1]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.3.1
[0.3.0]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.3.0
[0.2.0]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.2.0
[0.1.5]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.1.5
[0.1.4]: https://github.com/nextest-rs/nextest/releases/tag/quick-junit-0.1.4
[0.1.3]: https://github.com/diem/diem-devtools/releases/tag/quick-junit-0.1.3
[0.1.2]: https://github.com/diem/diem-devtools/releases/tag/quick-junit-0.1.2
[0.1.1]: https://github.com/diem/diem-devtools/releases/tag/quick-junit-0.1.1
[0.1.0]: https://github.com/diem/diem-devtools/releases/tag/quick-junit-0.1.0
