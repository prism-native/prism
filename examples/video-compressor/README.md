# High-quality video compressor

This example uses the native Prism file dialogs and the permission-gated process API to run [FFmpeg](https://ffmpeg.org/).

It encodes video with `libx264 -crf 18` and the `slow` preset. This is visually lossless for typical footage and usually produces a smaller file. Audio and subtitle streams are copied without re-encoding. The output is created beside the source with a `_compressed` suffix, such as `clip_compressed.mp4`.

CRF 18 is not mathematically lossless, and no encoder can guarantee a smaller output for every source. The source video must have FFmpeg available as `ffmpeg` on `PATH`. On Windows, verify this with `Get-Command ffmpeg`; restart Prism after installing it or changing `PATH`.

Run it from the repository root:

```powershell
prism run examples/video-compressor
```
