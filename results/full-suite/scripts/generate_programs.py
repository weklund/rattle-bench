#!/usr/bin/env python3
"""Write matched dialect-Rust programs for Experiments B and C."""

from __future__ import annotations

from pathlib import Path

ROOT = Path("/workspace/results/full-suite/programs")


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def loc(text: str) -> int:
    return sum(1 for line in text.splitlines() if line.strip())


def module_body(mod_index: int, n_fns: int, salt: int) -> str:
    lines = [
        f"pub fn mix_{mod_index}(mut acc: u64) -> u64 {{",
        f"    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add({salt});",
    ]
    for i in range(n_fns):
        lines.append(f"    acc = helper_{mod_index}_{i}(acc);")
        lines.append(
            f"    acc = acc.rotate_left({(i % 31) + 1}).wrapping_add(acc ^ {1000 + mod_index * 17 + i});"
        )
    lines.append("    acc")
    lines.append("}")
    lines.append("")
    for i in range(n_fns):
        lines.extend(
            [
                f"pub fn helper_{mod_index}_{i}(x: u64) -> u64 {{",
                f"    let y = x.wrapping_mul({3 + (i % 11)}).wrapping_add({mod_index + i});",
                f"    let z = y.rotate_right({(i % 15) + 1}) ^ x;",
                f"    z.wrapping_add(y ^ {mod_index * 31 + i})",
                "}",
                "",
            ]
        )
    return "\n".join(lines)


def write_scale(name: str, n_mods: int, fns_per_mod: int) -> dict:
    base = ROOT / "compile" / name
    rattle = base / "rattle"
    rust = base / "rust"
    main_lines = [
        f"// matched compile program {name}",
        "mod leaf;",
    ]
    for i in range(n_mods):
        main_lines.append(f"mod m{i};")
    main_lines += [
        "",
        "fn checksum() -> u64 {",
        "    let mut acc = leaf::tweak(leaf::SEED);",
    ]
    for i in range(n_mods):
        main_lines.append(f"    acc = m{i}::mix_{i}(acc);")
        main_lines.append(f"    acc = acc.wrapping_add(m{i}::helper_{i}_0(acc));")
    main_lines += [
        "    acc",
        "}",
        "",
        "fn main() {",
        '    println!("{}", checksum());',
        "}",
        "",
    ]
    main = "\n".join(main_lines)
    leaf = "pub const SEED: u64 = 0x1234_5678_9ABC_DEF0;\n\npub fn tweak(x: u64) -> u64 {\n    x.wrapping_add(SEED)\n}\n"
    write(rattle / "main.rs", main)
    write(rust / "src" / "main.rs", main)
    write(rattle / "leaf.rs", leaf)
    write(rust / "src" / "leaf.rs", leaf)
    total = loc(main) + loc(leaf)
    for i in range(n_mods):
        body = module_body(i, fns_per_mod, 17 + i)
        write(rattle / f"m{i}.rs", body)
        write(rust / "src" / f"m{i}.rs", body)
        total += loc(body)
    cargo = f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[profile.dev]
opt-level = 0
debug = true

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
"""
    write(rust / "Cargo.toml", cargo)
    return {"name": name, "modules": n_mods, "approx_loc": total}


def write_runtime() -> None:
    programs = {
        "matmul": r'''// Compute-bound dense matrix multiply, n=192.
const N: usize = 192;

fn kernel(a: &[f64], b: &[f64], c: &mut [f64]) {
    for i in 0..N {
        for k in 0..N {
            let aik = a[i * N + k];
            for j in 0..N {
                c[i * N + j] += aik * b[k * N + j];
            }
        }
    }
}

fn main() {
    let mut a = vec![0.0f64; N * N];
    let mut b = vec![0.0f64; N * N];
    let mut c = vec![0.0f64; N * N];
    for i in 0..N * N {
        a[i] = ((i * 17 + 3) % 100) as f64 / 100.0;
        b[i] = ((i * 29 + 7) % 100) as f64 / 50.0;
    }
    let start = std::time::Instant::now();
    kernel(&a, &b, &mut c);
    let ns = start.elapsed().as_nanos();
    let mut checksum = 0.0f64;
    for v in &c {
        checksum += *v;
    }
    println!("{checksum:.6} {ns}");
}
''',
        "matmul_unchecked": r'''// Same matmul with unchecked indexing.
const N: usize = 192;

fn kernel(a: &[f64], b: &[f64], c: &mut [f64]) {
    for i in 0..N {
        for k in 0..N {
            let aik = unsafe { *a.get_unchecked(i * N + k) };
            for j in 0..N {
                unsafe {
                    *c.get_unchecked_mut(i * N + j) += aik * *b.get_unchecked(k * N + j);
                }
            }
        }
    }
}

fn main() {
    let mut a = vec![0.0f64; N * N];
    let mut b = vec![0.0f64; N * N];
    let mut c = vec![0.0f64; N * N];
    for i in 0..N * N {
        a[i] = ((i * 17 + 3) % 100) as f64 / 100.0;
        b[i] = ((i * 29 + 7) % 100) as f64 / 50.0;
    }
    let start = std::time::Instant::now();
    kernel(&a, &b, &mut c);
    let ns = start.elapsed().as_nanos();
    let mut checksum = 0.0f64;
    for v in &c {
        checksum += *v;
    }
    println!("{checksum:.6} {ns}");
}
''',
        "prefix": r'''// Bounds-check-sensitive prefix sum plus binary search.
const N: usize = 1 << 20;

fn prefix(src: &[u64], dst: &mut [u64]) {
    let mut acc = 0u64;
    for i in 0..src.len() {
        acc = acc.wrapping_add(src[i]);
        dst[i] = acc;
    }
}

fn search(dst: &[u64], key: u64) -> usize {
    let mut lo = 0usize;
    let mut hi = dst.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if dst[mid] < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn main() {
    let mut src = vec![0u64; N];
    let mut dst = vec![0u64; N];
    let mut x = 0xC0FFEE01u64;
    for i in 0..N {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        src[i] = (x % 97) + 1;
    }
    let start = std::time::Instant::now();
    prefix(&src, &mut dst);
    let mut hits = 0usize;
    for k in 0..4096u64 {
        hits = hits.wrapping_add(search(&dst, k.wrapping_mul(1234567)));
    }
    let ns = start.elapsed().as_nanos();
    println!("{} {} {}", dst[N - 1], hits, ns);
}
''',
        "prefix_unchecked": r'''// Same prefix/search kernel with unchecked indexing.
const N: usize = 1 << 20;

fn prefix(src: &[u64], dst: &mut [u64]) {
    let mut acc = 0u64;
    for i in 0..src.len() {
        unsafe {
            acc = acc.wrapping_add(*src.get_unchecked(i));
            *dst.get_unchecked_mut(i) = acc;
        }
    }
}

fn search(dst: &[u64], key: u64) -> usize {
    let mut lo = 0usize;
    let mut hi = dst.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if unsafe { *dst.get_unchecked(mid) } < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn main() {
    let mut src = vec![0u64; N];
    let mut dst = vec![0u64; N];
    let mut x = 0xC0FFEE01u64;
    for i in 0..N {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        src[i] = (x % 97) + 1;
    }
    let start = std::time::Instant::now();
    prefix(&src, &mut dst);
    let mut hits = 0usize;
    for k in 0..4096u64 {
        hits = hits.wrapping_add(search(&dst, k.wrapping_mul(1234567)));
    }
    let ns = start.elapsed().as_nanos();
    println!("{} {} {}", dst[N - 1], hits, ns);
}
''',
        "parse": r'''// Allocation and parsing: tokenize a generated text and evaluate integer expressions.
fn main() {
    let mut text = String::new();
    for i in 0..20000u32 {
        if i > 0 {
            text.push(' ');
        }
        text.push_str(&format!("{}+{}*{}", i % 97, (i * 3) % 89, (i * 7) % 83));
    }
    let start = std::time::Instant::now();
    let mut total = 0i64;
    for part in text.split_whitespace() {
        let mut nums = [0i64; 3];
        let mut n = 0usize;
        let mut cur = 0i64;
        let mut in_num = false;
        for b in part.bytes() {
            if b.is_ascii_digit() {
                cur = cur * 10 + (b - b'0') as i64;
                in_num = true;
            } else if in_num {
                nums[n] = cur;
                n += 1;
                cur = 0;
                in_num = false;
            }
        }
        if in_num {
            nums[n] = cur;
        }
        total = total.wrapping_add(nums[0] + nums[1] * nums[2]);
    }
    let ns = start.elapsed().as_nanos();
    println!("{total} {ns}");
}
''',
        "sort_hash": r'''// Sort and hash deterministic pseudo-random u64s.
const N: usize = 200_000;

fn hash_all(xs: &[u64]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for x in xs {
        h ^= *x;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn main() {
    let mut xs = vec![0u64; N];
    let mut x = 0x123456789abcdef0u64;
    for i in 0..N {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        xs[i] = x;
    }
    let start = std::time::Instant::now();
    xs.sort_unstable();
    let h = hash_all(&xs);
    let ns = start.elapsed().as_nanos();
    println!("{} {} {}", xs[0], h, ns);
}
''',
    }
    # parse_unchecked is the same source: the hot path uses iterators/bytes, not slice indexing.
    programs["parse_unchecked"] = programs["parse"]
    programs["sort_hash_unchecked"] = programs["sort_hash"]

    for name, src in programs.items():
        write(ROOT / "runtime" / "rattle" / name / "main.rs", src)
        write(ROOT / "runtime" / "rust" / name / "src" / "main.rs", src)
        write(
            ROOT / "runtime" / "rust" / name / "Cargo.toml",
            f"""[package]
name = "{name.replace('_', '-')}"
version = "0.1.0"
edition = "2021"

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
""",
        )


def main() -> None:
    scales = [
        write_scale("small", 2, 6),
        write_scale("medium", 10, 28),
        write_scale("large", 40, 36),
    ]
    write_runtime()
    print(scales)


if __name__ == "__main__":
    main()
