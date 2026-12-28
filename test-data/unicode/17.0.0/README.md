# Historical V2 Unicode 17 assignment boundary

The synthetic selection fixture is independently derived from official
Unicode 17.0.0 General_Category Cn (unassigned) scalar ranges:
<https://www.unicode.org/Public/17.0.0/ucd/extracted/DerivedGeneralCategory.txt>
(SHA-256 d62e5bab70ca74f099343f71224fa051cb1fdd61a1ab45c0488c44cfc0b6102e).
The projection contains 735 inclusive ranges covering 814,730
unassigned scalars, SHA-256 92025ce352b7b2a603422e07c24da977345d2ef777b9d6044a6f90c0e48d3022. Generate with
tools/generate_v2_unicode17_unassigned.py and the pinned official input.
Unicode data is available under the Unicode Data Files and Software License
<https://www.unicode.org/terms_of_use.html>.

The existing pinned Unicode 18 NormalizationTest.txt has SHA-256 25a50d816764b04abfb4a646d3eb2b2a803284c3873d9a06757b94fe4513dde3.
It includes every distinct Unicode 17 conformance input (37,671) and 55
additional assigned-only distinct inputs. Select input columns containing
no Unicode 17 unassigned scalar: 100,295 of the 100,855 total columns.
For **all** columns, the normative expected NFKC value is c4 per UAX #15,
independently of either Antispam version.

For historical assigned-only columns, freeze complete observable V2 model
view results (prepared text and flags, word and char tokens) from immutable
Antispam source ada658d5f78552a115a09a5b0d75e7b2daf361da, preprocess.rs
Git blob 514d68c8b257120375417a96ab865f9880b1eaf9, pinned
unicode-normalization 0.1.25, Rust 1.100.1. Serialize each result tuple with
serde_json and newline, in the official corpus's column order, then SHA-256
the stream. Frozen reference: 3e52f8df241973736ac30acc946c8bb5636ff818c01c39ceb62ba93cb655c3d5.
This digest is a historical compatibility reference, not a normative
correctness oracle. Never regenerate it from the candidate itself.

The updated 0.1.26 module independently produced exactly the same digest
for all selected columns, and zero differences across all 100,170 Unicode 17
conformance columns. Of the 100,855 Unicode 18 columns, 270 prepared views
changed (180 word, 270 char token results); all changed input columns contain
at least one independently Unicode 17 unassigned scalar. V2 preprocessing
identifier and model metadata stay unchanged. These are synthetic data
compatibility measurements, not real-text model evaluation.
