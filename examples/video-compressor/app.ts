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

function losslessOutputPath(path) {
  const slash = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  const fileNameStart = slash + 1;
  const extension = path.lastIndexOf(".");
  const hasExtension = extension > fileNameStart;

  if (!hasExtension) return path + "_lossless";
  return path.slice(0, extension) + "_lossless" + path.slice(extension);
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
  outputFile.setText(losslessOutputPath(path));
  status.setText("Source selected. The lossless output will be saved beside it.");
}

function compressVideo() {
  if (!sourcePath) {
    status.setText("Select a source video first.");
    return;
  }

  const destination = losslessOutputPath(sourcePath);
  outputFile.setText(destination);
  status.setText("Compressing… FFmpeg is working. This may take a while.");

  // -qp 0 makes libx264 lossless: decoded video pixels are preserved.
  // Audio and subtitle streams are copied instead of being re-encoded.
  let result;
  try {
    result = prism.process.run("ffmpeg", [
      "-y",
      "-i",
      sourcePath,
      "-map",
      "0",
      "-c:v",
      "libx264",
      "-qp",
      "0",
      "-preset",
      "medium",
      "-c:a",
      "copy",
      "-c:s",
      "copy",
      destination,
    ]);
  } catch (error) {
    status.setText("FFmpeg was not found. Install it, add it to PATH, then restart Prism.");
    console.error("Could not start ffmpeg:", error);
    return;
  }

  if (result.status === 0) {
    status.setText(
      "Done. Video quality was preserved exactly. Lossless output is not guaranteed to be smaller for every source."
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
      text("Lossless Video Compressor", {
        height: 36,
        fontSize: 26,
        color: "#f8fafc",
      }),
      text("Re-encode with FFmpeg without reducing video quality.", {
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
            "Compress losslessly",
            { width: 175, height: 36, backgroundColor: "#059669", hoverBackgroundColor: "#10b981", borderRadius: 8 },
            compressVideo
          ),
        ]
      ),
      status,
      text("Requires FFmpeg available as `ffmpeg` on PATH. Output uses the `_lossless` suffix and may be larger when the source is already highly compressed.", {
        height: 42,
        fontSize: 12,
        color: "#64748b",
      }),
    ]
  )
);
