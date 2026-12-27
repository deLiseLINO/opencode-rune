#!/usr/bin/env python3
"""Checks an app's ad-hoc signature as `codesign --verify --strict` does: every page of the executable, Info.plist,
the resource list, and every file against that list. rcodesign writes signatures, but its own check is not reliable."""
import hashlib, os, plistlib, struct, sys

LC_CODE_SIGNATURE = 0x1D
CODE_DIRECTORY, REQUIREMENTS, INFO, RESOURCES = 0, 2, 1, 3


def fail(message):
    sys.exit(f"{sys.argv[1]}: {message}")


def digest(data):
    return hashlib.sha256(data).digest()


def signature(data):
    """The blobs of a thin 64-bit Mach-O's signature by slot."""
    magic, _, _, _, count, _, _, _ = struct.unpack_from("<8I", data)
    if magic != 0xFEEDFACF:
        fail("not a thin 64-bit Mach-O")
    at = 32
    for _ in range(count):
        command, size = struct.unpack_from("<2I", data, at)
        if command == LC_CODE_SIGNATURE:
            start = struct.unpack_from("<I", data, at + 8)[0]
            blobs = struct.unpack_from(">I", data, start + 8)[0]
            slots = {}
            for index in range(blobs):
                slot, offset = struct.unpack_from(">2I", data, start + 12 + 8 * index)
                length = struct.unpack_from(">I", data, start + offset + 4)[0]
                slots[slot] = data[start + offset : start + offset + length]
            return start, slots
        at += size
    fail("the executable is not signed")


contents = os.path.join(sys.argv[1], "Contents")
with open(os.path.join(contents, "Info.plist"), "rb") as file:
    info = file.read()
with open(os.path.join(contents, "_CodeSignature", "CodeResources"), "rb") as file:
    resources = file.read()
plist = plistlib.loads(info)
main = os.path.join("MacOS", plist["CFBundleExecutable"])
with open(os.path.join(contents, main), "rb") as file:
    code = file.read()

start, slots = signature(code)
directory = slots[CODE_DIRECTORY]
_, _, _, _, hashes, name, special, pages, limit = struct.unpack_from(">9I", directory)
size, kind, _, page = struct.unpack_from("4B", directory, 36)
if (size, kind) != (32, 2) or limit != start:
    fail("unexpected code directory")
if directory[name : directory.index(b"\0", name)].decode() != plist["CFBundleIdentifier"]:
    fail("the signature names another identifier")
page = 1 << page
if pages != -(-limit // page):
    fail("the signature does not cover the executable")
for index in range(pages):
    if digest(code[index * page : min((index + 1) * page, limit)]) != directory[hashes + index * 32 :][:32]:
        fail(f"page {index} of the executable was changed after signing")
for slot, data in ((INFO, info), (REQUIREMENTS, slots[REQUIREMENTS]), (RESOURCES, resources)):
    if slot > special or digest(data) != directory[hashes - slot * 32 :][:32]:
        fail(f"signature slot {slot} does not match")

listed = plistlib.loads(resources)["files2"]
found = set()
for folder, folders, files in os.walk(contents):
    for name in files + [entry for entry in folders if os.path.islink(os.path.join(folder, entry))]:
        path = os.path.join(folder, name)
        key = os.path.relpath(path, contents)
        if key in (main, "Info.plist", "PkgInfo") or key.startswith("_CodeSignature/"):
            continue
        found.add(key)
        entry = listed.get(key)
        if entry is None:
            fail(f"{key} is not sealed")
        if os.path.islink(path):
            good = entry.get("symlink") == os.readlink(path)
        else:
            with open(path, "rb") as file:
                good = entry.get("hash2") == digest(file.read())
        if not good:
            fail(f"{key} was changed after signing")
if missing := set(listed) - found:
    fail(f"sealed files are missing: {sorted(missing)}")
