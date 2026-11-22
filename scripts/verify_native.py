#!/usr/bin/env python3
"""Verify the packaged HAP contains the expected native libraries."""
import argparse
import struct
import sys
import zipfile
from pathlib import Path

# ELF machine types for supported ABIs
ELF_MACHINE = {
    183: "aarch64",
    62: "x86_64",
    40: "arm",
}

ABI_TO_MACHINE = {
    "arm64-v8a": 183,
    "x86_64": 62,
    "armeabi-v7a": 40,
}


def check_hap(hap_path: Path, expected_bundle: str, abis: list[str]) -> bool:
    ok = True
    with zipfile.ZipFile(hap_path, "r") as zf:
        names = zf.namelist()

        # Check bundle name in module.json
        module_json = None
        for name in names:
            if name.endswith("module.json"):
                module_json = zf.read(name).decode("utf-8")
                break
        if module_json:
            if expected_bundle in module_json:
                print(f"  [OK] bundle name: {expected_bundle}")
            else:
                print(f"  [FAIL] bundle name not found: {expected_bundle}")
                ok = False
        else:
            print("  [WARN] module.json not found in HAP")

        # Check native libraries for each ABI
        for abi in abis:
            machine = ABI_TO_MACHINE.get(abi)
            if machine is None:
                print(f"  [WARN] unknown ABI: {abi}")
                continue
            lib_name = f"libmaterialcraft.so"
            found = False
            for name in names:
                if f"libs/{abi}/{lib_name}" in name or f"lib/{abi}/{lib_name}" in name:
                    data = zf.read(name)
                    if len(data) > 20:
                        # Check ELF magic and machine type
                        if data[:4] == b"\x7fELF":
                            elf_machine = struct.unpack_from("<H", data, 18)[0]
                            if elf_machine == machine:
                                print(f"  [OK] {abi}: {lib_name} (ELF machine={elf_machine})")
                            else:
                                print(f"  [FAIL] {abi}: {lib_name} wrong machine {elf_machine} != {machine}")
                                ok = False
                            found = True
                            break
                        else:
                            print(f"  [FAIL] {abi}: {lib_name} is not ELF")
                            ok = False
                            found = True
                            break
            if not found:
                print(f"  [FAIL] {abi}: {lib_name} not found in HAP")
                ok = False

    return ok


def main():
    parser = argparse.ArgumentParser(description="Verify HAP native libraries")
    parser.add_argument("hap", type=Path, help="Path to HAP file")
    parser.add_argument("--expected-bundle", default="cn.shaliuxin.materialcraft")
    parser.add_argument("--abis", nargs="+", default=["arm64-v8a", "x86_64"])
    args = parser.parse_args()

    if not args.hap.exists():
        print(f"HAP not found: {args.hap}")
        sys.exit(1)

    print(f"Verifying: {args.hap}")
    ok = check_hap(args.hap, args.expected_bundle, args.abis)
    if ok:
        print("All checks passed.")
        sys.exit(0)
    else:
        print("Some checks FAILED.")
        sys.exit(1)


if __name__ == "__main__":
    main()
