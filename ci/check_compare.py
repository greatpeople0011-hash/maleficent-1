"""Positive and fail-closed integration checks against a Linux build and SBOM."""
import shutil, tempfile, sys, subprocess
from pathlib import Path
from compare import collect, HOSTS

def test(binary, inventory):
    if binary.name != "maleficent-demo."+HOSTS["linux"]+".bin":
        raise ValueError("expected Linux x86_64 artifact")
    with tempfile.TemporaryDirectory() as work:
        inputs=Path(work)/"inputs"
        hosts={"linux":HOSTS["linux"]}
        for i in (1,2):
            folder=inputs/f"build-linux-{i}"
            folder.mkdir(parents=True)
            shutil.copyfile(binary,folder/binary.name)
            shutil.copyfile(binary.parent/"build.txt",folder/"build.txt")
        (inputs/"inventory").mkdir()
        shutil.copyfile(inventory,inputs/"inventory"/"bom.json")
        paired=Path(work)/"matched"
        collect(inputs, paired,hosts)
        cmd=["sha256sum","--check","--strict","SHA256SUMS"]
        subprocess.run(cmd,cwd=paired,check=True)
        for path in (folder/binary.name, paired/binary.name):
            with path.open("ab") as f:
                f.write(b"changed")
        if subprocess.run(cmd,cwd=paired,capture_output=True).returncode==0:
            raise AssertionError("accepted a changed release")
        try:
            collect(inputs,Path(work)/"bad",hosts)
        except ValueError as err:
            if "rebuild mismatch" not in str(err):
                raise
            print("PASS: rejected changed release bytes and mismatched builds")
        else:
            raise AssertionError("accepted mismatched builds")

if __name__=="__main__":
    test(Path(sys.argv[1]),Path(sys.argv[2]))
