use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use simd_benches::rand_bytes;
use unicode_simd::AsOut;

pub fn bench_utf16_swap_endianness(c: &mut Criterion) {
    let mut group = c.benchmark_group("utf16-swap-endianness");
    for bytes in [32, 128, 512, 8192, 131_072] {
        let src: Vec<u16> = rand_bytes(bytes / 2).into_iter().map(u16::from).collect();
        let mut dst = vec![0; src.len()];
        group.throughput(Throughput::Bytes(bytes as u64));
        group.bench_with_input(
            BenchmarkId::new("unicode-simd/auto", bytes),
            src.as_slice(),
            |b, src| {
                b.iter(|| {
                    let swapped =
                        unicode_simd::utf16_swap_endianness(black_box(src), black_box(dst.as_mut_slice()).as_out());
                    black_box(swapped.len());
                })
            },
        );
    }
}

pub fn bench_utf32_swap_endianness(c: &mut Criterion) {
    let mut group = c.benchmark_group("utf32-swap-endianness");
    for bytes in [32, 128, 512, 8192, 131_072] {
        let src: Vec<u32> = rand_bytes(bytes / 4).into_iter().map(u32::from).collect();
        let mut dst = vec![0; src.len()];
        group.throughput(Throughput::Bytes(bytes as u64));
        group.bench_with_input(
            BenchmarkId::new("unicode-simd/auto", bytes),
            src.as_slice(),
            |b, src| {
                b.iter(|| {
                    let swapped =
                        unicode_simd::utf32_swap_endianness(black_box(src), black_box(dst.as_mut_slice()).as_out());
                    black_box(swapped.len());
                })
            },
        );
    }
}

criterion_group!(benches, bench_utf16_swap_endianness, bench_utf32_swap_endianness);
criterion_main!(benches);
