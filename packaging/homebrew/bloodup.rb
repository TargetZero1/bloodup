class Bloodup < Formula
  desc "Cross-platform toolchain manager, doctor, and CLI suite installer for Blood"
  homepage "https://github.com/TargetZero1/bloodup"
  version "1.1.0"
  license "MIT"

  # Source build formula until prebuilt macOS/Linux release tarballs are published.
  url "https://github.com/TargetZero1/bloodup/archive/refs/tags/v#{version}.tar.gz"
  sha256 "REPLACE_WITH_SOURCE_TARBALL_SHA256"

  depends_on "rust" => :build

  def install
    system "cargo", "install", "--locked", "--path", "apps/cli", *std_cargo_args
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/bloodup --version")
  end
end
