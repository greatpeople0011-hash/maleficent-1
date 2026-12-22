"""One clean build per runner. Supply SOURCE_DATE_EPOCH when outside Git."""
from pathlib import Path
import os, subprocess, shutil, tempfile, sys

def run(*cmd):
    return subprocess.check_output(cmd, text=True).strip()

def main():
    root = Path.cwd().resolve()
    dest = Path(sys.argv[1])
    dest.mkdir(exist_ok=False, parents=True)
    rust = run("rustc", "-vV")
    host = next(s.split()[1] for s in rust.splitlines() if s.startswith("host:"))
    epoch = os.environ.get("SOURCE_DATE_EPOCH") or run("git", "show", "-s", "--format=%ct", "HEAD")
    suffix = ".exe" if "windows" in host else ""
    flags = [f"--remap-path-prefix={root}=/src"]
    if "msvc" in host:
        flags += ["-Clink-arg=/Brepro"]
    if "apple" in host:
        flags += ["-Clink-arg=-Wl,-no_uuid"]
    with tempfile.TemporaryDirectory() as temp:
        flags.append(f"--remap-path-prefix={temp}=/build")
        env = dict(os.environ, CARGO_TARGET_DIR=temp, CARGO_INCREMENTAL="0",
                   CARGO_ENCODED_RUSTFLAGS=chr(31).join(flags),
                   SOURCE_DATE_EPOCH=str(int(epoch)), TZ="UTC")
        subprocess.run(["cargo", "build", "--release", "--frozen", "--bin", "maleficent-demo"],
                       env=env, check=True)
        name = "maleficent-demo" + suffix
        shutil.copyfile(Path(temp)/"release"/name, dest/(name+"."+host+".bin"))
    (dest/"build.txt").write_text(
        f"{rust}\n{run('cargo', '-V')}\nepoch={epoch}\n"
        f"image={os.getenv('ImageOS','local')} {os.getenv('ImageVersion','local')}\n"
        f"source={os.getenv('GITHUB_SHA','local')}\n", encoding="utf-8")

if __name__ == "__main__":
    main()
