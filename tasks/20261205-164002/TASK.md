# `Value::Decimal { raw, decimals }` for fixed-point fields

- STATUS: OPEN
- PRIORITY: 70

Render on the writer thread instead of formatting at the call site. Needed when a program logs prices.
