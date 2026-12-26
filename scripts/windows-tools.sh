# Shared by the other scripts: finds the tools that build for Windows on a Mac.
# Setup, once: brew install makensis llvm lld && cargo install --locked cargo-xwin
target=x86_64-pc-windows-msvc
export PATH="$(brew --prefix llvm)/bin:$(brew --prefix lld)/bin:$PATH"

for tool in makensis llvm-rc clang-cl lld-link cargo-xwin; do
  if ! command -v "$tool" >/dev/null; then
    echo "Missing $tool. Run: brew install makensis llvm lld && cargo install --locked cargo-xwin" >&2
    exit 1
  fi
done
