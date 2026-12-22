"""Linux core-library line gate using the pinned Rust LLVM tools."""
import json, os, subprocess, tempfile
from pathlib import Path

def output(*command, **kwargs):
    return subprocess.check_output(command, text=True, **kwargs)

def measure():
    sysroot = Path(output("rustc","--print","sysroot").strip())
    host = next(line.split()[1] for line in output("rustc","-vV").splitlines() if line.startswith("host:"))
    llvm = sysroot/"lib"/"rustlib"/host/"bin"
    with tempfile.TemporaryDirectory() as build:
        root = Path(build)
        env = dict(os.environ, RUSTFLAGS="-C instrument-coverage", CARGO_TARGET_DIR=build,
                   LLVM_PROFILE_FILE=str(root/"%p-%m.profraw"))
        log = output("cargo","test","--tests","--frozen","--no-run","--message-format=json",env=env)
        objects = []
        for line in log.splitlines():
            item = json.loads(line)
            if item.get("executable") and item["profile"]["test"]:
                path = item["executable"]
                subprocess.run([path],env=env,check=True)
                objects += ["-object",path]
        data = root/"merged.profdata"
        subprocess.run([llvm/"llvm-profdata","merge","-sparse",*root.glob("*.profraw"),"-o",data],check=True)
        report = json.loads(output(llvm/"llvm-cov","export","-summary-only",
                                   "-instr-profile",data,*objects))
        lines = [f["summary"]["lines"] for f in report["data"][0]["files"]
                 if Path(f["filename"]).resolve()==Path("src/lib.rs").resolve()]
        if len(lines)!=1 or not lines[0]["count"]:
            raise SystemExit("Missing core library coverage")
        core = lines[0]
        print(f'Core lines: {core["covered"]}/{core["count"]} ({core["percent"]:.2f}%)')
        if core["percent"]<80:
            raise SystemExit("Core coverage below 80%")

if __name__ == "__main__":
    measure()
