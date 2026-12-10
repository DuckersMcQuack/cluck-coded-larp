//! Compiles D3D12 Memory Allocator and the layer's two C functions over it (`d3d12ma/`), for
//! `src/texheap.rs`, and the overlay's blend pass (`src/overlay/blend.hlsl`) to DXIL with dxc,
//! for hosts whose own `D3DCompile` cannot make it (Wine's vkd3d-shader). Only a Windows target
//! has D3D12.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=d3d12ma");
    // The directory line covers files added or removed; these name the files
    // compiled below and the header both of them include, so an edit of one
    // reruns the build even where a directory timestamp would not.
    println!("cargo:rerun-if-changed=d3d12ma/D3D12MemAlloc.cpp");
    println!("cargo:rerun-if-changed=d3d12ma/D3D12MemAlloc.h");
    println!("cargo:rerun-if-changed=d3d12ma/shim.cpp");
    println!("cargo:rerun-if-changed=src/overlay/blend.hlsl");
    println!("cargo:rerun-if-env-changed=DXC");
    overlay_blend(&PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")));
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .include("d3d12ma")
        .file("d3d12ma/D3D12MemAlloc.cpp")
        .file("d3d12ma/shim.cpp")
        .warnings(false)
        .compile("larp_d3d12ma");
}

/// The overlay's blend pass (`src/overlay/blend.hlsl`: `corner` and `shade`, its root signature
/// inside) compiled by dxc to `$OUT_DIR/overlay_blend_{vs,ps}.dxil`, for when the runtime's
/// D3DCompile refuses it (Wine), which left every overlay picture pasted without its alpha.
fn overlay_blend(out: &std::path::Path) {
    let dxc = std::env::var_os("DXC").filter(|d| !d.is_empty()).unwrap_or_else(|| "dxc".into());
    for (entry, target, file) in [("corner", "vs_6_0", "overlay_blend_vs.dxil"), ("shade", "ps_6_0", "overlay_blend_ps.dxil")] {
        let to = out.join(file);
        let o = Command::new(&dxc)
            .args(["-T", target, "-E", entry, "-O3", "-HV", "2018", "-Fo"])
            .arg(&to)
            .arg("src/overlay/blend.hlsl")
            .output();
        if !o.as_ref().is_ok_and(|o| o.status.success()) {
            let why = o.map(|o| String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("").to_owned()).unwrap_or_else(|e| e.to_string());
            println!("cargo:warning=dxc could not compile the overlay blend {entry}: compiled at run time only ({why})");
            let _ = std::fs::write(&to, []);
        }
    }
}
