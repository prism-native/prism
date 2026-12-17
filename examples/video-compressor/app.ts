const { box, text, button, divider, mount } = prism.ui;

const selectedFile = text("No source video selected", {
  height: 28,
  fontSize: 14,
  color: "#cbd5e1",
});

const outputFile = text("No output file selected", {
  height: 28,
  fontSize: 14,
  color: "#cbd5e1",
});

const status = text("Select a video to begin.", {
  height: 52,
  fontSize: 14,
  color: "#94a3b8",
});

let sourcePath = "";

function compressedOutputPath(path) {
  const slash = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  const fileNameStart = slash + 1;
  const extension = path.lastIndexOf(".");
  const hasExtension = extension > fileNameStart;

  if (!hasExtension) return path + "_compressed";
  return path.slice(0, extension) + "_compressed" + path.slice(extension);
}

function chooseSource() {
  const path = prism.dialog.openFile({
    title: "Select a video",
    filters: [
      { name: "Video files", extensions: ["mp4", "mkv", "mov", "avi", "webm", "m4v"] },
      { name: "All files", extensions: ["*"] },
    ],
  });

  if (!path) return;
  sourcePath = path;
  selectedFile.setText(path);
  outputFile.setText(compressedOutputPath(path));
  status.setText("Source selected. The lossless output will be saved beside it.");
}

async function compressVideo() {
  if (!sourcePath) {
    status.setText("Select a source video first.");
    return;
  }

  const destination = compressedOutputPath(sourcePath);
  outputFile.setText(destination);
  status.setText("Compressing… FFmpeg is working. This may take a while.");

  // CRF 18 is a high-quality, visually lossless setting for typical footage.
  // Audio and subtitle streams are copied instead of being re-encoded.
  let result;
  try {
    result = await prism.process.runAsync("ffmpeg", [
      "-y",
      "-i",
      sourcePath,
      "-map",
      "0",
      "-c:v",
      "libx264",
      "-crf",
      "18",
      "-preset",
      "slow",
      "-c:a",
      "copy",
      "-c:s",
      "copy",
      destination,
    ]);
  } catch (error) {
    const message = error && error.message ? error.message : String(error);
    status.setText("FFmpeg could not run: " + message.slice(-360));
    console.error("FFmpeg process failed:", error);
    return;
  }

  if (result.status === 0) {
    status.setText(
      "Done. The video was encoded at high visual quality. Size reduction is not guaranteed for every source."
    );
    prism.shell.showInFolder(destination);
  } else {
    const error = (result.stderr || result.stdout || "FFmpeg failed.").trim();
    status.setText("Compression failed: " + error.slice(-420));
  }
}

mount(
  box(
    {
      width: "100%",
      height: "100%",
      flexDirection: "column",
      padding: 28,
      gap: 16,
      backgroundColor: "#0b1120",
    },
    [
      text("High-Quality Video Compressor", {
        height: 36,
        fontSize: 26,
        color: "#f8fafc",
      }),
      text("Reduce video size while keeping excellent visual quality.", {
        height: 24,
        fontSize: 14,
        color: "#94a3b8",
      }),
      divider(),
      box(
        {
          flexDirection: "column",
          gap: 10,
          padding: 18,
          backgroundColor: "#111827",
          borderColor: "#1f2937",
          borderWidth: 1,
          borderRadius: 12,
        },
        [
          text("Source video", { height: 22, fontSize: 15, color: "#f8fafc" }),
          selectedFile,
          button(
            "Choose video…",
            { width: 145, height: 36, backgroundColor: "#2563eb", hoverBackgroundColor: "#3b82f6", borderRadius: 8 },
            chooseSource
          ),
        ]
      ),
      box(
        {
          flexDirection: "column",
          gap: 10,
          padding: 18,
          backgroundColor: "#111827",
          borderColor: "#1f2937",
          borderWidth: 1,
          borderRadius: 12,
        },
        [
          text("Output video (same folder)", { height: 22, fontSize: 15, color: "#f8fafc" }),
          outputFile,
          button(
            "Compress at high quality",
            { width: 175, height: 36, backgroundColor: "#059669", hoverBackgroundColor: "#10b981", borderRadius: 8 },
            compressVideo
          ),
        ]
      ),
      status,
      text("Requires FFmpeg available as `ffmpeg` on PATH. Output uses the `_compressed` suffix. CRF 18 is visually lossless, but exact size reduction depends on the source.", {
        height: 42,
        fontSize: 12,
        color: "#64748b",
      }),
    ]
  )
);
