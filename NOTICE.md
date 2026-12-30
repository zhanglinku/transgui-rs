# Third-Party Notices & Attributions

## Project Inspiration & Attribution

TransGUI RS is an independent, clean-room Rust + GPUI reimplementation inspired by the
classic open-source **Transmission Remote GUI (`transgui`)** project originally created by
**Yury Sidorov** and continued by the **transmission-remote-gui** community
(<https://github.com/transmission-remote-gui/transgui>, licensed under GPL-2.0).

No Pascal/Lazarus source code from `transgui` is copied or included in this repository.
TransGUI RS communicates directly with the Transmission daemon via its public JSON-RPC
specification.

## Transmission Trademark Notice

"Transmission" is a trademark of the Transmission Project
(<https://transmissionbt.com/>). TransGUI RS is an independent third-party client and is
not affiliated with or endorsed by the Transmission Project.

## GeoIP Database Notice

This product includes GeoLite2 data created by MaxMind, available from
<https://www.maxmind.com>, converted to legacy format (`GeoIP.dat` / `GeoIPv6.dat`,
e.g. via `mailfud.org/geoip-legacy`) and distributed under CC BY-SA 4.0.

## Country Flags & Open-Source Crates

Country flag PNG assets (`assets/flags/`) and Rust crate dependencies — `gpui`
(Apache-2.0), `tokio` (MIT), `reqwest` (MIT/Apache-2.0), `serde` (MIT/Apache-2.0), and
others — remain the property of their respective authors under their original licenses.