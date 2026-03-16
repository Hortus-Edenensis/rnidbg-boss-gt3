# rnidbg-boss-gt3

Standalone GT3 helper crate for `rnidbg-boss`.

It has two jobs:

1. Reconstruct the Boss APK GT3 call chain from static DEX evidence.
2. Provide a Web-GT3-style image pipeline with:
   - image decoding and color-space conversion
   - edge extraction with `imageproc::edges::canny`
   - async image fetch with `reqwest + tokio`
   - human-ish trajectory generation with `rand`

The crate does not attempt to bypass captcha providers. It is meant for
contract reconstruction, local analysis, and trace-aligned tooling.
