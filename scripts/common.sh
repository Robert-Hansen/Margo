# Every script here starts with this. It goes to the main folder and stops at the first error.
# macOS has Bash 3.2, so keep away from newer things such as `declare -A` and `mapfile`.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# In PowerShell, `bash` can be the one of WSL, which knows nothing about the Rust of Windows.
gitBash="/mnt/c/Program Files/Git/bin/bash.exe"
if [[ $PWD == /mnt/* && -x $gitBash ]]; then
    exec "$gitBash" "scripts/$(basename "$0")" "$@"
fi

# The Rust that rust-toolchain.toml asks for, and not another one that is installed.
PATH=$HOME/.cargo/bin:$PATH

ending=
case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) ending=.exe ;;
esac

fail() {
    echo "$*" >&2
    exit 1
}

# Prints the comment at the top of the script.
help() {
    awk 'NR > 1 && !/^#/ { exit } NR > 1 { sub(/^# ?/, ""); print }' "scripts/$(basename "$0")"
}
