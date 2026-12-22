"""Collect exactly one matching pair for each supported host. Fail before signing."""
import hashlib, shutil, sys, json
from pathlib import Path

HOSTS={"linux":"x86_64-unknown-linux-gnu", "windows":"x86_64-pc-windows-msvc", "macos":"aarch64-apple-darwin"}
def collect(inputs, output, hosts):
    output.mkdir(parents=True,exist_ok=False)
    for os_name, host in hosts.items():
        suffix=".exe" if os_name=="windows" else ""
        name=f"maleficent-demo{suffix}.{host}.bin"
        a,b=(inputs/f"build-{os_name}-{i}" for i in [1,2])
        x,y=(d/name for d in (a,b))
        if x.stat().st_size==0 or x.read_bytes()!=y.read_bytes():
            raise ValueError(f"rebuild mismatch: {host}")
        shutil.copyfile(x,output/name)
        for i,d in enumerate([a,b],1):
            shutil.copyfile(d/"build.txt",output/f"{host}-{i}.txt")
    sbom=inputs/"inventory"/"bom.json"
    doc=json.loads(sbom.read_bytes())
    if (doc["bomFormat"]!="CycloneDX" or doc["specVersion"]!="1.5" or
        doc["metadata"]["component"]["name"]!="maleficent-core"):
        raise ValueError("unexpected SBOM")
    shutil.copyfile(sbom, output/"bom.json")
    lines=[hashlib.sha256(p.read_bytes()).hexdigest()+"  "+p.name+"\n" for p in sorted(output.iterdir())]
    (output/"SHA256SUMS").write_bytes("".join(lines).encode("ascii"))

if __name__=="__main__":
    collect(Path(sys.argv[1]),Path(sys.argv[2]),HOSTS)
