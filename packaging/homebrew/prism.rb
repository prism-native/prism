class Prism < Formula
  desc "Zero-WebView, GPU-rendered JavaScript desktop runtime"
  homepage "https://github.com/georgechitechi/prism"
  version "0.2.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/georgechitechi/prism/releases/download/v0.2.0/prism-macos-arm64"
    else
      url "https://github.com/georgechitechi/prism/releases/download/v0.2.0/prism-macos-x64"
    end
  end

  on_linux do
    url "https://github.com/georgechitechi/prism/releases/download/v0.2.0/prism-linux-x64"
  end

  def install
    bin.install Dir["prism-*"].first => "prism"
  end

  test do
    assert_match "Prism Standalone Desktop Runtime", shell_output("#{bin}/prism --help")
  end
end
