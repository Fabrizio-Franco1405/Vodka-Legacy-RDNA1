#!/usr/bin/env python3
import sys
from pathlib import Path


def patch_tree(root: Path) -> None:
    nl = chr(10)
    gpu = root / "crates/larp-gpu/src"

    # 1) larp-opus/build.rs: SSE4.1 explicito para clang-cl en Linux (cargo-xwin)
    opus = root / "crates/larp-opus/build.rs"
    if opus.is_file():
        txt = opus.read_text()
        if "/clang:-msse4.1" not in txt and "cc::Build::new()" in txt:
            txt = txt.replace(
                "cc::Build::new()",
                '{ let mut b = cc::Build::new(); b.flag_if_supported("/clang:-msse4.1"); b }',
            )
            opus.write_text(txt)

    # 2) pipeline/host.rs: cache thread_local! para DXIL Validator en mesh_emu
    hp = gpu / "pipeline/host.rs"
    htxt = hp.read_text()
    if "fn validate_dxil(" not in htxt:
        helper = nl.join([
            "",
            "fn validate_dxil(dxil: &mut Vec<u8>) -> Option<()> {",
            "    use larp_shader::emit::validator::Validator;",
            "    use std::cell::RefCell;",
            "    static PATH: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();",
            "    thread_local! {",
            "        static VALIDATOR: RefCell<Option<Result<Validator, String>>> = const { RefCell::new(None) };",
            "    }",
            "    VALIDATOR.with(|cell| {",
            "        let mut slot = cell.borrow_mut();",
            "        let res = slot.get_or_insert_with(|| {",
            "            let path = PATH.get_or_init(Validator::default_path);",
            "            Validator::load(path.as_deref())",
            "        });",
            "        res.as_mut().ok()?.validate(dxil).ok()",
            "    })",
            "}",
            "",
        ])
        htxt = htxt.replace("fn mesh_fast_interface_matches(", helper + nl + "fn mesh_fast_interface_matches(", 1)

        lines = htxt.splitlines(keepends=True)
        out, i, removed = [], 0, 0
        while i < len(lines):
            s = lines[i].strip()
            if s.startswith("let mut validator = ") and "Validator::load(" in s:
                removed += 1
                if not s.endswith(";"):
                    i += 1
                i += 1
                continue
            out.append(lines[i])
            i += 1
        assert removed == 5, f"Esperaba 5 Validator::load, encontre {removed}"
        htxt = "".join(out)

        calls = 0
        needle, suffix = "validator.validate(", ").ok()?;"
        while needle in htxt:
            a = htxt.index(needle)
            b = htxt.index(suffix, a)
            arg = htxt[a + len(needle):b]
            htxt = htxt[:a] + f"validate_dxil({arg})?;" + htxt[b + len(suffix):]
            calls += 1
        assert calls >= 5, f"Esperaba >=5 validator.validate, encontre {calls}"
        htxt = htxt.replace("use larp_shader::emit::{self, validator::Validator};", "use larp_shader::emit;")
        hp.write_text(htxt)

    # 3) cardmem.rs: activar packs_on nativamente para AMD bajo Wine/Proton (<10 GB)
    cp = gpu / "cardmem.rs"
    ctxt = cp.read_text()
    old_packs = "fn packs_on(amd: bool, wine: bool, budget: u64) -> bool {" + nl + "    amd && !wine && budget < SHARE_UNDER" + nl + "}"
    if old_packs in ctxt:
        new_packs = "fn packs_on(amd: bool, _wine: bool, budget: u64) -> bool {" + nl + "    amd && budget < SHARE_UNDER" + nl + "}"
        ctxt = ctxt.replace(old_packs, new_packs, 1)
        ctxt = ctxt.replace("assert!(!packs_on(true, true, gb(6) + (512 << 20)));", "assert!(packs_on(true, true, gb(6) + (512 << 20)));")
        ctxt = ctxt.replace("assert!(!packs_on(true, true, gb(10) - 1));", "assert!(packs_on(true, true, gb(10) - 1));")
        cp.write_text(ctxt)

    # 4) ownedslab.rs: umbral 7680 MiB para RX 5700 XT (8176 MiB bajo RADV)
    op = gpu / "ownedslab.rs"
    otxt = op.read_text()
    otxt = otxt.replace("dedicated_bytes >= (8u64 << 30)", "dedicated_bytes >= ((7u64 << 30) + (512u64 << 20))", 1)
    op.write_text(otxt)

    # 5) mesh_emu.rs + pipeline/manifest.rs: scoped_barriers, root_delta y LARP_MESH_FAST=1 bajo Wine
    mp = gpu / "mesh_emu.rs"
    mtxt = mp.read_text()
    mtxt = mtxt.replace(
        'std::env::var_os("LARP_MESH_SCOPED_BARRIERS").is_some_and(|v| v == "1")',
        'std::env::var_os("LARP_MESH_SCOPED_BARRIERS").is_none_or(|v| v != "0")',
        1,
    )
    old_rd = "fn root_delta_enabled_for(value: Option<&str>) -> bool {" + nl + '    value == Some("1")' + nl + "}"
    new_rd = "fn root_delta_enabled_for(value: Option<&str>) -> bool {" + nl + '    value != Some("0")' + nl + "}"
    mtxt = mtxt.replace(old_rd, new_rd, 1)
    mtxt = mtxt.replace(
        'assert_eq!(root_delta_enabled_for(value), value == Some("1"));',
        'assert_eq!(root_delta_enabled_for(value), value != Some("0"));',
        1,
    )
    old_fast = nl.join([
        "fn fast_enabled_for(value: Option<&str>, wine: bool, clear: bool, auto: bool) -> bool {",
        "    !wine && !clear && match value {",
        '        Some("1") => true,',
        "        None => auto,",
        "        _ => false,",
        "    }",
        "}",
    ])
    new_fast = nl.join([
        "fn fast_enabled_for(value: Option<&str>, wine: bool, clear: bool, auto: bool) -> bool {",
        "    !clear && match value {",
        '        Some("1") => true,',
        "        None => !wine && auto,",
        "        _ => false,",
        "    }",
        "}",
    ])
    mtxt = mtxt.replace(old_fast, new_fast, 1)
    mtxt = mtxt.replace(
        '!wine && !clear && (value == Some("1") || (value.is_none() && auto))',
        '!clear && (value == Some("1") || (value.is_none() && !wine && auto))',
        1,
    )
    mp.write_text(mtxt)

    manp = gpu / "pipeline/manifest.rs"
    mantxt = manp.read_text()
    anchor = '    "LARP_AMD_RT_REBUILD",'
    additions = [f'    "{k}",' for k in ["LARP_MESH_SCOPED_BARRIERS", "LARP_MESH_ROOT_DELTA", "LARP_ASYNC_COMPUTE"] if f'"{k}"' not in mantxt]
    if additions and anchor in mantxt:
        mantxt = mantxt.replace(anchor, anchor + nl + nl.join(additions), 1)
        manp.write_text(mantxt)

    print(f"OK: parches RDNA1 Vodka 0.7.7 verificados/aplicados en {root}")


if __name__ == "__main__":
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("../vodka-dev-077/vodka-candidate")
    patch_tree(target)
