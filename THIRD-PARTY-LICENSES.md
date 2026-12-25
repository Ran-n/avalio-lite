<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 16:34:46.062725
+ Revised: 	2026/12/21 00:42:17.990376
-->

# Third-party licences

avalio lite is built with the open-source crates below, each under the licence named next to it; every crate's page links to its source and the full licence text. Where a crate offers a choice (`MIT OR Apache-2.0`), avalio lite uses it under either.

Slint, the toolkit the window is drawn with, is used under the Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0; Settings › About shows the attribution it asks for.

`openssl-src` and `sqlcipher-src` carry the C code of OpenSSL (Apache-2.0) and of SQLCipher and SQLite, which is built into the app; SQLCipher's licence is at the end.

This file is written by `tests/third_party.rs` from Cargo.lock; don't edit it by hand. It may name a crate only the tests use, but never misses one the app is built with.

| Crate | Version | Licence |
|---|---|---|
| [accesskit](https://crates.io/crates/accesskit/0.24.1) | 0.24.1 | MIT OR Apache-2.0 |
| [accesskit_consumer](https://crates.io/crates/accesskit_consumer/0.38.0) | 0.38.0 | MIT OR Apache-2.0 |
| [accesskit_windows](https://crates.io/crates/accesskit_windows/0.34.0) | 0.34.0 | MIT OR Apache-2.0 |
| [accesskit_winit](https://crates.io/crates/accesskit_winit/0.33.2) | 0.33.2 | Apache-2.0 |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| [allocator-api2](https://crates.io/crates/allocator-api2/0.2.22) | 0.2.22 | MIT OR Apache-2.0 |
| [annotate-snippets](https://crates.io/crates/annotate-snippets/0.12.18) | 0.12.18 | MIT OR Apache-2.0 |
| [anstyle](https://crates.io/crates/anstyle/1.0.15) | 1.0.15 | MIT OR Apache-2.0 |
| [arboard](https://crates.io/crates/arboard/3.7.0) | 3.7.0 | MIT OR Apache-2.0 |
| [arrayref](https://crates.io/crates/arrayref/0.3.9) | 0.3.9 | BSD-2-Clause |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.9) | 0.7.9 | MIT OR Apache-2.0 |
| [ash](https://crates.io/crates/ash/0.38.0+1.3.281) | 0.38.0+1.3.281 | MIT OR Apache-2.0 |
| [atoi_simd](https://crates.io/crates/atoi_simd/0.18.1) | 0.18.1 | MIT OR Apache-2.0 |
| [aws-lc-rs](https://crates.io/crates/aws-lc-rs/1.20.0) | 1.20.0 | ISC AND (Apache-2.0 OR ISC) |
| [aws-lc-sys](https://crates.io/crates/aws-lc-sys/0.48.0) | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) |
| [base64](https://crates.io/crates/base64/0.23.1) | 0.23.1 | MIT OR Apache-2.0 |
| [bincode](https://crates.io/crates/bincode/2.0.1) | 2.0.1 | MIT |
| [bit-set](https://crates.io/crates/bit-set/0.10.0) | 0.10.0 | Apache-2.0 OR MIT |
| [bit-vec](https://crates.io/crates/bit-vec/0.9.1) | 0.9.1 | Apache-2.0 OR MIT |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | MIT OR Apache-2.0 |
| [blake2](https://crates.io/crates/blake2/0.11.0) | 0.11.0 | MIT OR Apache-2.0 |
| [blake3](https://crates.io/crates/blake3/1.8.9) | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.12.3 | MIT OR Apache-2.0 |
| [borsh](https://crates.io/crates/borsh/1.9.0) | 1.9.0 | MIT OR Apache-2.0 |
| [borsh-derive](https://crates.io/crates/borsh-derive/1.9.0) | 1.9.0 | Apache-2.0 |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.4) | 3.20.4 | MIT OR Apache-2.0 |
| [by_address](https://crates.io/crates/by_address/1.2.1) | 1.2.1 | MIT OR Apache-2.0 |
| [bytemuck](https://crates.io/crates/bytemuck/1.25.2) | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| [bytemuck_derive](https://crates.io/crates/bytemuck_derive/1.12.1) | 1.12.1 | Zlib OR Apache-2.0 OR MIT |
| [byteorder](https://crates.io/crates/byteorder/1.5.1) | 1.5.1 | Unlicense OR MIT |
| [byteorder-lite](https://crates.io/crates/byteorder-lite/0.1.0) | 0.1.0 | Unlicense OR MIT |
| [bytes](https://crates.io/crates/bytes/1.12.2) | 1.12.2 | MIT |
| [calamine](https://crates.io/crates/calamine/0.39.0) | 0.39.0 | MIT |
| [cfb](https://crates.io/crates/cfb/0.16.0) | 0.16.0 | MIT |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | MIT OR Apache-2.0 |
| [chrono](https://crates.io/crates/chrono/0.4.46) | 0.4.46 | MIT OR Apache-2.0 |
| clavren-client | 0.8.0 | see its licence file |
| clavren-protocol | 0.8.0 | see its licence file |
| [clipboard-win](https://crates.io/crates/clipboard-win/5.5.1) | 5.5.1 | BSL-1.0 |
| [clru](https://crates.io/crates/clru/0.6.3) | 0.6.3 | MIT |
| [cmov](https://crates.io/crates/cmov/0.5.4) | 0.5.4 | Apache-2.0 OR MIT |
| [codepage](https://crates.io/crates/codepage/0.1.3) | 0.1.3 | Apache-2.0 OR MIT |
| [codespan-reporting](https://crates.io/crates/codespan-reporting/0.13.1) | 0.13.1 | Apache-2.0 |
| [color_quant](https://crates.io/crates/color_quant/1.1.0) | 1.1.0 | MIT |
| [const-field-offset](https://crates.io/crates/const-field-offset/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [const-field-offset-macro](https://crates.io/crates/const-field-offset-macro/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [constant_time_eq](https://crates.io/crates/constant_time_eq/0.6.2) | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| [convert_case](https://crates.io/crates/convert_case/0.10.0) | 0.10.0 | MIT |
| [core_detect](https://crates.io/crates/core_detect/1.0.0) | 1.0.0 | MIT/Apache-2.0 |
| [countme](https://crates.io/crates/countme/3.0.1) | 3.0.1 | MIT OR Apache-2.0 |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.6) | 1.5.6 | MIT OR Apache-2.0 |
| [critical-section](https://crates.io/crates/critical-section/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [crossbeam-channel](https://crates.io/crates/crossbeam-channel/0.5.17) | 0.5.17 | MIT OR Apache-2.0 |
| [crossbeam-deque](https://crates.io/crates/crossbeam-deque/0.8.8) | 0.8.8 | MIT OR Apache-2.0 |
| [crossbeam-epoch](https://crates.io/crates/crossbeam-epoch/0.9.21) | 0.9.21 | MIT OR Apache-2.0 |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils/0.8.23) | 0.8.23 | MIT OR Apache-2.0 |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | MIT OR Apache-2.0 |
| [ctutils](https://crates.io/crates/ctutils/0.4.9) | 0.4.9 | Apache-2.0 OR MIT |
| [cursor-icon](https://crates.io/crates/cursor-icon/1.2.0) | 1.2.0 | MIT OR Apache-2.0 OR Zlib |
| [curve25519-dalek](https://crates.io/crates/curve25519-dalek/5.1.0) | 5.1.0 | BSD-3-Clause |
| [curve25519-dalek-derive](https://crates.io/crates/curve25519-dalek-derive/0.1.1) | 0.1.1 | MIT/Apache-2.0 |
| [data-url](https://crates.io/crates/data-url/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [debug_unsafe](https://crates.io/crates/debug_unsafe/0.1.4) | 0.1.4 | MIT OR Apache-2.0 |
| [derive_more](https://crates.io/crates/derive_more/2.1.1) | 2.1.1 | MIT |
| [derive_more-impl](https://crates.io/crates/derive_more-impl/2.1.1) | 2.1.1 | MIT |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | MIT OR Apache-2.0 |
| [dirs](https://crates.io/crates/dirs/7.0.0) | 7.0.0 | MIT OR Apache-2.0 |
| [dirs-sys](https://crates.io/crates/dirs-sys/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | MIT OR Apache-2.0 |
| [document-features](https://crates.io/crates/document-features/0.2.12) | 0.2.12 | MIT OR Apache-2.0 |
| [dpi](https://crates.io/crates/dpi/0.1.2) | 0.1.2 | Apache-2.0 AND MIT |
| [ed25519](https://crates.io/crates/ed25519/3.0.0) | 3.0.0 | Apache-2.0 OR MIT |
| [ed25519-dalek](https://crates.io/crates/ed25519-dalek/3.0.0) | 3.0.0 | BSD-3-Clause |
| [either](https://crates.io/crates/either/1.19.0) | 1.19.0 | MIT OR Apache-2.0 |
| [encoding_rs](https://crates.io/crates/encoding_rs/0.8.44) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | Apache-2.0 OR MIT |
| [error-code](https://crates.io/crates/error-code/3.4.0) | 3.4.0 | BSL-1.0 |
| [euclid](https://crates.io/crates/euclid/0.22.14) | 0.22.14 | MIT OR Apache-2.0 |
| [fallible-iterator](https://crates.io/crates/fallible-iterator/0.3.0) | 0.3.0 | MIT/Apache-2.0 |
| [fallible-streaming-iterator](https://crates.io/crates/fallible-streaming-iterator/0.1.9) | 0.1.9 | MIT/Apache-2.0 |
| [fast-float2](https://crates.io/crates/fast-float2/0.2.4) | 0.2.4 | MIT OR Apache-2.0 |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [fdeflate](https://crates.io/crates/fdeflate/0.3.7) | 0.3.7 | MIT OR Apache-2.0 |
| [femtovg](https://crates.io/crates/femtovg/0.27.0) | 0.27.0 | MIT OR Apache-2.0 |
| [field-offset](https://crates.io/crates/field-offset/0.3.7) | 0.3.7 | MIT OR Apache-2.0 |
| [fixed_decimal](https://crates.io/crates/fixed_decimal/0.7.3) | 0.7.3 | Unicode-3.0 |
| [flate2](https://crates.io/crates/flate2/1.1.11) | 1.1.11 | MIT OR Apache-2.0 |
| [float-cmp](https://crates.io/crates/float-cmp/0.9.0) | 0.9.0 | MIT |
| [fnv](https://crates.io/crates/fnv/1.0.7) | 1.0.7 | Apache-2.0 / MIT |
| [foldhash](https://crates.io/crates/foldhash/0.2.0) | 0.2.0 | Zlib |
| [font-types](https://crates.io/crates/font-types/0.12.7) | 0.12.7 | MIT OR Apache-2.0 |
| [fontdb](https://crates.io/crates/fontdb/0.24.0) | 0.24.0 | MIT |
| [fontique](https://crates.io/crates/fontique/0.11.1) | 0.11.1 | Apache-2.0 OR MIT |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.3) | 1.2.3 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.4.4 | MIT OR Apache-2.0 |
| [gif](https://crates.io/crates/gif/0.14.2) | 0.14.2 | MIT OR Apache-2.0 |
| [glow](https://crates.io/crates/glow/0.18.0) | 0.18.0 | MIT OR Apache-2.0 OR Zlib |
| [glutin](https://crates.io/crates/glutin/0.32.3) | 0.32.3 | Apache-2.0 |
| [glutin-winit](https://crates.io/crates/glutin-winit/0.5.0) | 0.5.0 | MIT |
| [glutin_egl_sys](https://crates.io/crates/glutin_egl_sys/0.7.1) | 0.7.1 | Apache-2.0 |
| [glutin_wgl_sys](https://crates.io/crates/glutin_wgl_sys/0.6.1) | 0.6.1 | Apache-2.0 |
| [gpu-allocator](https://crates.io/crates/gpu-allocator/0.28.0) | 0.28.0 | MIT OR Apache-2.0 |
| [grid](https://crates.io/crates/grid/1.0.1) | 1.0.1 | MIT |
| [half](https://crates.io/crates/half/2.7.1) | 2.7.1 | MIT OR Apache-2.0 |
| [harfrust](https://crates.io/crates/harfrust/0.12.0) | 0.12.0 | MIT |
| [hashbrown](https://crates.io/crates/hashbrown/0.14.5) | 0.14.5 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.16.1) | 0.16.1 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.17.2 | MIT OR Apache-2.0 |
| [hashlink](https://crates.io/crates/hashlink/0.12.3) | 0.12.3 | MIT OR Apache-2.0 |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [htmlparser](https://crates.io/crates/htmlparser/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [http](https://crates.io/crates/http/1.6.0) | 1.6.0 | MIT OR Apache-2.0 |
| [httparse](https://crates.io/crates/httparse/1.10.1) | 1.10.1 | MIT OR Apache-2.0 |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.16) | 0.4.16 | MIT OR Apache-2.0 |
| [i-slint-backend-selector](https://crates.io/crates/i-slint-backend-selector/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-backend-testing](https://crates.io/crates/i-slint-backend-testing/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-backend-winit](https://crates.io/crates/i-slint-backend-winit/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-common](https://crates.io/crates/i-slint-common/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-compiler](https://crates.io/crates/i-slint-compiler/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-core](https://crates.io/crates/i-slint-core/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-core-macros](https://crates.io/crates/i-slint-core-macros/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-renderer-femtovg](https://crates.io/crates/i-slint-renderer-femtovg/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-renderer-skia](https://crates.io/crates/i-slint-renderer-skia/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [i-slint-renderer-software](https://crates.io/crates/i-slint-renderer-software/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [icu_collections](https://crates.io/crates/icu_collections/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_decimal](https://crates.io/crates/icu_decimal/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_decimal_data](https://crates.io/crates/icu_decimal_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_locale_fallback](https://crates.io/crates/icu_locale_fallback/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_locale_fallback_data](https://crates.io/crates/icu_locale_fallback_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_plurals](https://crates.io/crates/icu_plurals/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_plurals_data](https://crates.io/crates/icu_plurals_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_properties](https://crates.io/crates/icu_properties/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_provider](https://crates.io/crates/icu_provider/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_segmenter](https://crates.io/crates/icu_segmenter/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_segmenter_data](https://crates.io/crates/icu_segmenter_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | Apache-2.0 OR MIT |
| [image](https://crates.io/crates/image/0.25.10) | 0.25.10 | MIT OR Apache-2.0 |
| [image-webp](https://crates.io/crates/image-webp/0.2.5) | 0.2.5 | MIT OR Apache-2.0 |
| [imagesize](https://crates.io/crates/imagesize/0.15.0) | 0.15.0 | MIT |
| [imgref](https://crates.io/crates/imgref/1.12.3) | 1.12.3 | CC0-1.0 OR Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap/2.15.0) | 2.15.0 | Apache-2.0 OR MIT |
| [itertools](https://crates.io/crates/itertools/0.15.0) | 0.15.0 | MIT OR Apache-2.0 |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | MIT OR Apache-2.0 |
| [jiff](https://crates.io/crates/jiff/1.1.1) | 1.1.1 | Unlicense OR MIT |
| [jiff-core](https://crates.io/crates/jiff-core/1.1.1) | 1.1.1 | Unlicense OR MIT |
| [jiff-static](https://crates.io/crates/jiff-static/1.1.1) | 1.1.1 | Unlicense OR MIT |
| [jiff-tzdb](https://crates.io/crates/jiff-tzdb/1.0.0) | 1.0.0 | Unlicense OR MIT |
| [jiff-tzdb-platform](https://crates.io/crates/jiff-tzdb-platform/1.0.0) | 1.0.0 | Unlicense OR MIT |
| [keyboard-types](https://crates.io/crates/keyboard-types/0.7.0) | 0.7.0 | MIT OR Apache-2.0 |
| [kurbo](https://crates.io/crates/kurbo/0.13.2) | 0.13.2 | Apache-2.0 OR MIT |
| [lazy_static](https://crates.io/crates/lazy_static/1.5.1) | 1.5.1 | MIT OR Apache-2.0 |
| [libc](https://crates.io/crates/libc/0.2.192) | 0.2.192 | MIT OR Apache-2.0 |
| [libloading](https://crates.io/crates/libloading/0.8.9) | 0.8.9 | ISC |
| [libm](https://crates.io/crates/libm/0.2.16) | 0.2.16 | MIT |
| [libsqlite3-sys](https://crates.io/crates/libsqlite3-sys/0.40.0) | 0.40.0 | MIT |
| [linebender_resource_handle](https://crates.io/crates/linebender_resource_handle/0.1.1) | 0.1.1 | Apache-2.0 OR MIT |
| [litemap](https://crates.io/crates/litemap/0.8.3) | 0.8.3 | Unicode-3.0 |
| [litrs](https://crates.io/crates/litrs/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [lock_api](https://crates.io/crates/lock_api/0.4.14) | 0.4.14 | MIT OR Apache-2.0 |
| [log](https://crates.io/crates/log/0.4.35) | 0.4.35 | MIT OR Apache-2.0 |
| [lyon_algorithms](https://crates.io/crates/lyon_algorithms/1.0.22) | 1.0.22 | MIT OR Apache-2.0 |
| [lyon_extra](https://crates.io/crates/lyon_extra/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [lyon_geom](https://crates.io/crates/lyon_geom/1.0.20) | 1.0.20 | MIT OR Apache-2.0 |
| [lyon_path](https://crates.io/crates/lyon_path/1.0.19) | 1.0.19 | MIT OR Apache-2.0 |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | Unlicense OR MIT |
| [memmap2](https://crates.io/crates/memmap2/0.9.12) | 0.9.12 | MIT OR Apache-2.0 |
| [memoffset](https://crates.io/crates/memoffset/0.9.1) | 0.9.1 | MIT |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.8.9) | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| [moxcms](https://crates.io/crates/moxcms/0.8.2) | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| [muda](https://crates.io/crates/muda/0.19.3) | 0.19.3 | Apache-2.0 OR MIT |
| [multiversion_no_op](https://crates.io/crates/multiversion_no_op/1.0.0) | 1.0.0 | Apache-2.0 OR MIT |
| [naga](https://crates.io/crates/naga/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [naga-types](https://crates.io/crates/naga-types/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [natord](https://crates.io/crates/natord/1.0.9) | 1.0.9 | MIT |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | MIT OR Apache-2.0 |
| [num_enum](https://crates.io/crates/num_enum/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| [num_enum_derive](https://crates.io/crates/num_enum_derive/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 |
| [openssl-src](https://crates.io/crates/openssl-src/400.1.0+4.1.0) | 400.1.0+4.1.0 | MIT/Apache-2.0 |
| [openssl-sys](https://crates.io/crates/openssl-sys/0.9.119) | 0.9.119 | MIT |
| [option-ext](https://crates.io/crates/option-ext/0.2.0) | 0.2.0 | MPL-2.0 |
| [ordered-float](https://crates.io/crates/ordered-float/5.5.1) | 5.5.1 | MIT |
| [parking_lot](https://crates.io/crates/parking_lot/0.12.5) | 0.12.5 | MIT OR Apache-2.0 |
| [parking_lot_core](https://crates.io/crates/parking_lot_core/0.9.12) | 0.9.12 | MIT OR Apache-2.0 |
| [parlance](https://crates.io/crates/parlance/0.1.2) | 0.1.2 | Apache-2.0 OR MIT |
| [parley](https://crates.io/crates/parley/0.11.1) | 0.11.1 | Apache-2.0 OR MIT |
| [parley_data](https://crates.io/crates/parley_data/0.11.1) | 0.11.1 | Apache-2.0 OR MIT |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | MIT OR Apache-2.0 |
| [pico-args](https://crates.io/crates/pico-args/0.5.0) | 0.5.0 | MIT |
| [pin-project](https://crates.io/crates/pin-project/1.2.0) | 1.2.0 | Apache-2.0 OR MIT |
| [pin-project-internal](https://crates.io/crates/pin-project-internal/1.2.0) | 1.2.0 | Apache-2.0 OR MIT |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.19) | 0.2.19 | Apache-2.0 OR MIT |
| [pin-utils](https://crates.io/crates/pin-utils/0.1.1) | 0.1.1 | MIT OR Apache-2.0 |
| [pin-weak](https://crates.io/crates/pin-weak/1.1.0) | 1.1.0 | MIT |
| [png](https://crates.io/crates/png/0.18.1) | 0.18.1 | MIT OR Apache-2.0 |
| [polycool](https://crates.io/crates/polycool/0.4.0) | 0.4.0 | MIT OR Apache-2.0 |
| [portable-atomic](https://crates.io/crates/portable-atomic/1.15.0) | 1.15.0 | Apache-2.0 OR MIT |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.6) | 0.1.6 | Unicode-3.0 |
| [presser](https://crates.io/crates/presser/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 |
| [profiling](https://crates.io/crates/profiling/1.0.18) | 1.0.18 | MIT OR Apache-2.0 |
| [pulldown-cmark](https://crates.io/crates/pulldown-cmark/0.13.6) | 0.13.6 | MIT |
| [pxfm](https://crates.io/crates/pxfm/0.2.3) | 0.2.3 | BSD-3-Clause OR Apache-2.0 |
| [quick-error](https://crates.io/crates/quick-error/2.0.1) | 2.0.1 | MIT/Apache-2.0 |
| [quick-xml](https://crates.io/crates/quick-xml/0.42.0) | 0.42.0 | MIT |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [rand_core](https://crates.io/crates/rand_core/0.10.1) | 0.10.1 | MIT OR Apache-2.0 |
| [range-alloc](https://crates.io/crates/range-alloc/0.1.5) | 0.1.5 | MIT OR Apache-2.0 |
| [raw-window-handle](https://crates.io/crates/raw-window-handle/0.6.2) | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| [rayon](https://crates.io/crates/rayon/1.12.0) | 1.12.0 | MIT OR Apache-2.0 |
| [rayon-core](https://crates.io/crates/rayon-core/1.13.0) | 1.13.0 | MIT OR Apache-2.0 |
| [read-fonts](https://crates.io/crates/read-fonts/0.41.0) | 0.41.0 | MIT OR Apache-2.0 |
| [read-fonts](https://crates.io/crates/read-fonts/0.47.0) | 0.47.0 | MIT OR Apache-2.0 |
| [renderdoc-sys](https://crates.io/crates/renderdoc-sys/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [resvg](https://crates.io/crates/resvg/0.48.1) | 0.48.1 | Apache-2.0 OR MIT |
| [rfd](https://crates.io/crates/rfd/0.17.2) | 0.17.2 | MIT |
| [rgb](https://crates.io/crates/rgb/0.8.53) | 0.8.53 | MIT |
| [ring](https://crates.io/crates/ring/0.17.14) | 0.17.14 | Apache-2.0 AND ISC |
| [rowan](https://crates.io/crates/rowan/0.17.0) | 0.17.0 | MIT OR Apache-2.0 |
| [roxmltree](https://crates.io/crates/roxmltree/0.21.3) | 0.21.3 | MIT OR Apache-2.0 |
| [rspolib](https://crates.io/crates/rspolib/0.1.2) | 0.1.2 | MIT |
| [rusqlite](https://crates.io/crates/rusqlite/0.42.0) | 0.42.0 | MIT |
| [rust_xlsxwriter](https://crates.io/crates/rust_xlsxwriter/0.102.0) | 0.102.0 | MIT OR Apache-2.0 |
| [rustc-hash](https://crates.io/crates/rustc-hash/1.1.0) | 1.1.0 | Apache-2.0/MIT |
| [rustls](https://crates.io/crates/rustls/0.23.49) | 0.23.49 | Apache-2.0 OR ISC OR MIT |
| [rustls-pki-types](https://crates.io/crates/rustls-pki-types/1.16.0) | 1.16.0 | MIT OR Apache-2.0 |
| [rustls-platform-verifier](https://crates.io/crates/rustls-platform-verifier/0.7.1) | 0.7.1 | MIT OR Apache-2.0 |
| [rustls-webpki](https://crates.io/crates/rustls-webpki/0.103.17) | 0.103.17 | ISC |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | MIT OR Apache-2.0 |
| [scoped-tls-hkt](https://crates.io/crates/scoped-tls-hkt/0.1.5) | 0.1.5 | MIT/Apache-2.0 |
| [scopeguard](https://crates.io/crates/scopeguard/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [self-replace](https://crates.io/crates/self-replace/1.5.1) | 1.5.1 | Apache-2.0 |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json/1.0.157) | 1.0.157 | MIT OR Apache-2.0 |
| [serde_spanned](https://crates.io/crates/serde_spanned/1.1.3) | 1.1.3 | MIT OR Apache-2.0 |
| [sha2](https://crates.io/crates/sha2/0.11.3) | 0.11.3 | MIT OR Apache-2.0 |
| [signature](https://crates.io/crates/signature/3.0.0) | 3.0.0 | Apache-2.0 OR MIT |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | MIT |
| [simdutf8](https://crates.io/crates/simdutf8/0.1.5) | 0.1.5 | MIT OR Apache-2.0 |
| [simplecss](https://crates.io/crates/simplecss/0.2.2) | 0.2.2 | Apache-2.0 OR MIT |
| [siphasher](https://crates.io/crates/siphasher/1.0.6) | 1.0.6 | MIT OR Apache-2.0 |
| [skia-bindings](https://crates.io/crates/skia-bindings/0.153.3) | 0.153.3 | MIT |
| [skia-safe](https://crates.io/crates/skia-safe/0.153.3) | 0.153.3 | MIT |
| [skrifa](https://crates.io/crates/skrifa/0.44.0) | 0.44.0 | MIT OR Apache-2.0 |
| [skrifa](https://crates.io/crates/skrifa/0.50.0) | 0.50.0 | MIT OR Apache-2.0 |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT |
| [slint](https://crates.io/crates/slint/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [slint-macros](https://crates.io/crates/slint-macros/1.18.1) | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 |
| [slotmap](https://crates.io/crates/slotmap/1.1.1) | 1.1.1 | Zlib |
| [smallvec](https://crates.io/crates/smallvec/1.16.7) | 1.16.7 | MIT OR Apache-2.0 |
| [smol_str](https://crates.io/crates/smol_str/0.2.2) | 0.2.2 | MIT OR Apache-2.0 |
| [smol_str](https://crates.io/crates/smol_str/0.3.7) | 0.3.7 | MIT OR Apache-2.0 |
| [snafu](https://crates.io/crates/snafu/0.8.9) | 0.8.9 | MIT OR Apache-2.0 |
| [snafu-derive](https://crates.io/crates/snafu-derive/0.8.9) | 0.8.9 | MIT OR Apache-2.0 |
| [softbuffer](https://crates.io/crates/softbuffer/0.4.8) | 0.4.8 | MIT OR Apache-2.0 |
| [spin_on](https://crates.io/crates/spin_on/0.1.1) | 0.1.1 | Apache-2.0 OR MIT |
| [spirv](https://crates.io/crates/spirv/0.4.0+sdk-1.4.341.0) | 0.4.0+sdk-1.4.341.0 | Apache-2.0 |
| [sqlcipher-src](https://crates.io/crates/sqlcipher-src/420.0.0+sqlcipher-4.20.0-sqlite-3.54.1-libtomcrypt-1.18.2) | 420.0.0+sqlcipher-4.20.0-sqlite-3.54.1-libtomcrypt-1.18.2 | MIT AND BSD-3-Clause AND blessing AND WTFPL |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | MIT OR Apache-2.0 |
| [static_assertions](https://crates.io/crates/static_assertions/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [strict-num](https://crates.io/crates/strict-num/0.1.1) | 0.1.1 | MIT |
| [strum](https://crates.io/crates/strum/0.28.0) | 0.28.0 | MIT |
| [strum_macros](https://crates.io/crates/strum_macros/0.28.0) | 0.28.0 | MIT |
| [subtle](https://crates.io/crates/subtle/2.6.1) | 2.6.1 | BSD-3-Clause |
| [svgtypes](https://crates.io/crates/svgtypes/0.16.2) | 0.16.2 | Apache-2.0 OR MIT |
| [swash](https://crates.io/crates/swash/0.2.11) | 0.2.11 | Apache-2.0 OR MIT |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/3.0.10) | 3.0.10 | MIT OR Apache-2.0 |
| [synstructure](https://crates.io/crates/synstructure/0.14.0) | 0.14.0 | MIT |
| [sys-locale](https://crates.io/crates/sys-locale/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [taffy](https://crates.io/crates/taffy/0.10.1) | 0.10.1 | MIT |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 |
| [text-size](https://crates.io/crates/text-size/1.1.1) | 1.1.1 | MIT OR Apache-2.0 |
| [thiserror](https://crates.io/crates/thiserror/2.0.24) | 2.0.24 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.24) | 2.0.24 | MIT OR Apache-2.0 |
| [tiny-skia](https://crates.io/crates/tiny-skia/0.12.0) | 0.12.0 | BSD-3-Clause |
| [tiny-skia-path](https://crates.io/crates/tiny-skia-path/0.12.0) | 0.12.0 | BSD-3-Clause |
| [tinystr](https://crates.io/crates/tinystr/0.8.5) | 0.8.5 | Unicode-3.0 |
| [tinyvec](https://crates.io/crates/tinyvec/1.13.3) | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| [toml](https://crates.io/crates/toml/1.2.3+spec-1.1.0) | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.22+spec-1.1.0) | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_writer](https://crates.io/crates/toml_writer/1.2.0+spec-1.1.0) | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| [tracing](https://crates.io/crates/tracing/0.1.45) | 0.1.45 | MIT |
| [tracing-attributes](https://crates.io/crates/tracing-attributes/0.1.32) | 0.1.32 | MIT |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.37) | 0.1.37 | MIT |
| [typed-index-collections](https://crates.io/crates/typed-index-collections/3.5.0) | 3.5.0 | MIT OR Apache-2.0 |
| [typed-path](https://crates.io/crates/typed-path/0.13.0) | 0.13.0 | MIT OR Apache-2.0 |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | MIT OR Apache-2.0 |
| [unicase](https://crates.io/crates/unicase/2.10.0) | 2.10.0 | MIT OR Apache-2.0 |
| [unicode-bidi](https://crates.io/crates/unicode-bidi/0.3.18) | 0.3.18 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-linebreak](https://crates.io/crates/unicode-linebreak/0.1.5) | 0.1.5 | Apache-2.0 |
| [unicode-normalization](https://crates.io/crates/unicode-normalization/0.1.26) | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-script](https://crates.io/crates/unicode-script/0.5.9) | 0.5.9 | MIT OR Apache-2.0 |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.14.0) | 1.14.0 | MIT OR Apache-2.0 |
| [unicode-vo](https://crates.io/crates/unicode-vo/0.1.0) | 0.1.0 | MIT/Apache-2.0 |
| [unicode-width](https://crates.io/crates/unicode-width/0.2.3) | 0.2.3 | MIT OR Apache-2.0 |
| [unicode-xid](https://crates.io/crates/unicode-xid/0.2.6) | 0.2.6 | MIT OR Apache-2.0 |
| [untrusted](https://crates.io/crates/untrusted/0.9.0) | 0.9.0 | ISC |
| [unty](https://crates.io/crates/unty/0.0.4) | 0.0.4 | MIT OR Apache-2.0 |
| [ureq](https://crates.io/crates/ureq/3.6.0) | 3.6.0 | MIT OR Apache-2.0 |
| [ureq-proto](https://crates.io/crates/ureq-proto/0.7.2) | 0.7.2 | MIT OR Apache-2.0 |
| [url](https://crates.io/crates/url/2.5.9) | 2.5.9 | MIT OR Apache-2.0 |
| [usvg](https://crates.io/crates/usvg/0.48.1) | 0.48.1 | Apache-2.0 OR MIT |
| [utf8-zero](https://crates.io/crates/utf8-zero/0.8.1) | 0.8.1 | MIT OR Apache-2.0 |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.1.0) | 1.1.0 | Apache-2.0 OR MIT |
| [utf_types](https://crates.io/crates/utf_types/1.0.0) | 1.0.0 | Apache-2.0 OR MIT |
| [uuid](https://crates.io/crates/uuid/1.30.0) | 1.30.0 | Apache-2.0 OR MIT |
| [vtable](https://crates.io/crates/vtable/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [vtable-macro](https://crates.io/crates/vtable-macro/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [web-time](https://crates.io/crates/web-time/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [webbrowser](https://crates.io/crates/webbrowser/1.2.8) | 1.2.8 | MIT OR Apache-2.0 |
| [webpki-roots](https://crates.io/crates/webpki-roots/1.0.12) | 1.0.12 | CDLA-Permissive-2.0 |
| [weezl](https://crates.io/crates/weezl/0.1.12) | 0.1.12 | MIT OR Apache-2.0 |
| [wgpu](https://crates.io/crates/wgpu/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [wgpu-core](https://crates.io/crates/wgpu-core/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [wgpu-core-deps-windows-linux-android](https://crates.io/crates/wgpu-core-deps-windows-linux-android/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [wgpu-hal](https://crates.io/crates/wgpu-hal/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [wgpu-naga-bridge](https://crates.io/crates/wgpu-naga-bridge/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [wgpu-types](https://crates.io/crates/wgpu-types/30.0.2) | 30.0.2 | MIT OR Apache-2.0 |
| [windows](https://crates.io/crates/windows/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-collections](https://crates.io/crates/windows-collections/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-future](https://crates.io/crates/windows-future/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-implement](https://crates.io/crates/windows-implement/0.60.2) | 0.60.2 | MIT OR Apache-2.0 |
| [windows-interface](https://crates.io/crates/windows-interface/0.59.3) | 0.59.3 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.101.0) | 0.101.0 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-numerics](https://crates.io/crates/windows-numerics/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [windows-strings](https://crates.io/crates/windows-strings/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.101.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.52.0) | 0.52.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows-threading](https://crates.io/crates/windows-threading/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [winit](https://crates.io/crates/winit/0.30.13) | 0.30.13 | Apache-2.0 |
| [winnow](https://crates.io/crates/winnow/1.0.5) | 1.0.5 | MIT |
| [writeable](https://crates.io/crates/writeable/0.6.4) | 0.6.4 | Unicode-3.0 |
| [xmlwriter](https://crates.io/crates/xmlwriter/0.1.0) | 0.1.0 | MIT |
| [yazi](https://crates.io/crates/yazi/0.2.2) | 0.2.2 | Apache-2.0 OR MIT |
| [yoke](https://crates.io/crates/yoke/0.8.4) | 0.8.4 | Unicode-3.0 |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.4) | 0.8.4 | Unicode-3.0 |
| [zeno](https://crates.io/crates/zeno/0.3.3) | 0.3.3 | Apache-2.0 OR MIT |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.66) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.66) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | Unicode-3.0 |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.8) | 0.1.8 | Unicode-3.0 |
| [zeroize](https://crates.io/crates/zeroize/1.9.2) | 1.9.2 | Apache-2.0 OR MIT |
| [zeroize_derive](https://crates.io/crates/zeroize_derive/1.5.0) | 1.5.0 | Apache-2.0 OR MIT |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.5) | 0.2.5 | Unicode-3.0 |
| [zerovec](https://crates.io/crates/zerovec/0.11.9) | 0.11.9 | Unicode-3.0 |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.7) | 0.11.7 | Unicode-3.0 |
| [zip](https://crates.io/crates/zip/9.10.1) | 9.10.1 | MIT |
| [zlib-rs](https://crates.io/crates/zlib-rs/0.6.10) | 0.6.10 | Zlib |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT |
| [zopfli](https://crates.io/crates/zopfli/0.8.4) | 0.8.4 | Apache-2.0 |
| [zune-core](https://crates.io/crates/zune-core/0.5.6) | 0.5.6 | MIT OR Apache-2.0 OR Zlib |
| [zune-jpeg](https://crates.io/crates/zune-jpeg/0.5.19) | 0.5.19 | MIT OR Apache-2.0 OR Zlib |

## SQLCipher

```text
Copyright (c) 2025, ZETETIC LLC
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of the ZETETIC LLC nor the
      names of its contributors may be used to endorse or promote products
      derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY ZETETIC LLC ''AS IS'' AND ANY
EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL ZETETIC LLC BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```
