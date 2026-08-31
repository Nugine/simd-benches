use base64_simd::AsOut;
use simd_benches::{map_collect, rand_bytes, FnGroup};

use criterion::{black_box, criterion_group, criterion_main, AxisScale, PlotConfiguration};
use criterion::{BenchmarkId, Criterion, Throughput};

#[cfg(feature = "parallel")]
fn init_parallel_pool() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        rayon::ThreadPoolBuilder::new().num_threads(4).build_global().unwrap();
    });
}

pub fn bench_encode(c: &mut Criterion) {
    #[cfg(feature = "parallel")]
    init_parallel_pool();

    let mut group = c.benchmark_group("base64-encode");
    group.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

    let inputs: Vec<Vec<u8>> = {
        let mut cases = vec![16, 32, 64, 256, 1024, 4096, 64 * 1024];
        if cfg!(feature = "parallel") {
            cases.extend_from_slice(&[16 * 1024, 32 * 1024, 128 * 1024, 256 * 1024, 512 * 1024, 1024 * 1024]);
        }
        map_collect(cases, rand_bytes)
    };

    #[allow(clippy::type_complexity)]
    let functions: &FnGroup<fn(&[u8], &mut [u8])> = &[
        ("base64-simd/auto", |src, dst| {
            base64_simd::STANDARD.encode(src, dst.as_out()).unwrap();
        }),
        #[cfg(feature = "parallel")]
        ("base64-simd/parallel", |src, dst| {
            base64_simd::STANDARD.par_encode(src, dst.as_out()).unwrap();
        }),
        ("radix64/auto", |src, dst| {
            radix64::STD.encode_slice(src, dst);
        }),
        ("base64/fallback", |src, dst| {
            use base64::Engine as _;
            base64::prelude::BASE64_STANDARD.encode_slice(src, dst).unwrap();
        }),
        ("base64ct/fallback", |src, dst| {
            use base64ct::Encoding;
            base64ct::Base64::encode(src, dst).unwrap();
        }),
        ("data-encoding/fallback", |src, dst| {
            data_encoding::BASE64.encode_mut(src, dst);
        }),
        ("based64/fallback", |src, dst| {
            based64::STANDARD_CODEC.encode_to(src, dst).unwrap();
        }),
    ];

    for &(name, f) in functions {
        for src in &inputs {
            group.throughput(Throughput::Bytes(src.len() as u64));
            let id = BenchmarkId::new(name, src.len());

            let mut dst: Vec<u8> = vec![0; base64_simd::STANDARD.encoded_length(src.len())];

            group.bench_with_input(id, src.as_slice(), |b, src| {
                b.iter(|| f(black_box(src), black_box(dst.as_mut_slice())))
            });
        }
    }
}

pub fn bench_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("base64-decode");
    group.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

    let cases = [16, 32, 64, 256, 1024, 4096, 65536];
    let inputs: Vec<Vec<u8>> = map_collect(cases, |n| base64_simd::STANDARD.encode_type(rand_bytes(n)));

    #[allow(clippy::type_complexity)]
    let functions: &FnGroup<fn(&[u8], &mut [u8])> = &[
        ("base64-simd/auto", |src, dst| {
            base64_simd::STANDARD.decode(src, dst.as_out()).unwrap();
        }),
        ("radix64/auto", |src, dst| {
            radix64::STD.decode_slice(src, dst).unwrap();
        }),
        ("base64/fallback", |src, dst| {
            use base64::Engine as _;
            base64::prelude::BASE64_STANDARD.decode_slice(src, dst).unwrap();
        }),
        ("base64ct/fallback", |src, dst| {
            use base64ct::Encoding;
            base64ct::Base64::decode(src, dst).unwrap();
        }),
        ("data-encoding/fallback", |src, dst| {
            data_encoding::BASE64.decode_mut(src, dst).unwrap();
        }),
        ("based64/fallback", |src, dst| {
            based64::STANDARD_CODEC.decode_to(src, dst).unwrap();
        }),
    ];

    for &(name, f) in functions {
        for src in &inputs {
            group.throughput(Throughput::Bytes(src.len() as u64));
            let id = BenchmarkId::new(name, src.len());

            let mut dst: Vec<u8> = vec![0; base64_simd::STANDARD.estimated_decoded_length(src.len())];

            group.bench_with_input(id, src.as_slice(), |b, src| {
                b.iter(|| f(black_box(src), black_box(dst.as_mut_slice())))
            });
        }
    }
}

pub fn bench_check(c: &mut Criterion) {
    let mut group = c.benchmark_group("base64-check");
    group.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

    let cases = [16, 32, 64, 256, 1024, 4096, 65536];
    let inputs: Vec<Vec<u8>> = map_collect(cases, |n| base64_simd::STANDARD.encode_type(rand_bytes(n)));

    #[allow(clippy::type_complexity)]
    let functions: &FnGroup<fn(&[u8])> = &[
        ("base64-simd/auto", |src| {
            assert!(base64_simd::STANDARD.check(src).is_ok());
        }), //
    ];

    for &(name, f) in functions {
        for src in &inputs {
            group.throughput(Throughput::Bytes(src.len() as u64));
            let id = BenchmarkId::new(name, src.len());

            group.bench_with_input(id, src.as_slice(), |b, src| b.iter(|| f(black_box(src))));
        }
    }
}

pub fn bench_forgiving_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("base64-forgiving-decode");
    group.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

    let cases = [16, 32, 64, 256, 1024, 4096, 65536];
    let inputs: Vec<Vec<u8>> = map_collect(cases, |n| base64_simd::STANDARD.encode_type(rand_bytes(n)));

    #[allow(clippy::type_complexity)]
    let functions: &FnGroup<fn(&[u8], &mut [u8])> = &[
        ("base64-simd/auto", |src, dst| {
            base64_simd::forgiving_decode(src, dst.as_out()).unwrap();
        }), //
    ];

    for &(name, f) in functions {
        for src in &inputs {
            group.throughput(Throughput::Bytes(src.len() as u64));
            let id = BenchmarkId::new(name, src.len());

            let mut dst: Vec<u8> = vec![0; src.len()];

            group.bench_with_input(id, src.as_slice(), |b, src| {
                b.iter(|| f(black_box(src), black_box(dst.as_mut_slice())))
            });
        }
    }
}

fn add_mime_whitespace(src: &[u8]) -> Vec<u8> {
    let mut dst = Vec::with_capacity(src.len() + src.len() / 38);
    for chunk in src.chunks(76) {
        if !dst.is_empty() {
            dst.extend_from_slice(b"\r\n");
        }
        dst.extend_from_slice(chunk);
    }
    dst
}

fn add_dense_whitespace(src: &[u8]) -> Vec<u8> {
    let mut dst = Vec::with_capacity(src.len() * 5 / 4);
    for chunk in src.chunks(4) {
        dst.extend_from_slice(chunk);
        dst.push(b' ');
    }
    dst
}

pub fn bench_forgiving_decode_whitespace(c: &mut Criterion) {
    let mut group = c.benchmark_group("base64-forgiving-decode-whitespace");
    group.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

    for size in [256, 4096, 65536] {
        let clean: Vec<u8> = base64_simd::STANDARD.encode_type(rand_bytes(size));
        let inputs = [
            ("mime", add_mime_whitespace(&clean)),
            ("dense", add_dense_whitespace(&clean)),
        ];

        for (profile, src) in inputs {
            group.throughput(Throughput::Bytes(src.len() as u64));
            let id = BenchmarkId::new(format!("base64-simd/{profile}"), src.len());
            let mut dst = vec![0; src.len()];

            group.bench_with_input(id, src.as_slice(), |b, src| {
                b.iter(|| {
                    let decoded =
                        base64_simd::forgiving_decode(black_box(src), black_box(dst.as_mut_slice()).as_out()).unwrap();
                    black_box(decoded.len());
                })
            });
        }
    }
}

pub fn bench_encode_parallel_4(c: &mut Criterion) {
    #[cfg(feature = "parallel")]
    {
        init_parallel_pool();
        let mut group = c.benchmark_group("base64-encode-parallel-4");
        group.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

        for len in [16 * 1024, 32 * 1024, 64 * 1024, 128 * 1024] {
            let src = rand_bytes(len);
            let mut dst = vec![0; base64_simd::STANDARD.encoded_length(src.len())];
            group.throughput(Throughput::Bytes(src.len() as u64));

            group.bench_with_input(
                BenchmarkId::new("base64-simd/parallel", len),
                src.as_slice(),
                |b, src| {
                    b.iter(|| {
                        let encoded = base64_simd::STANDARD
                            .par_encode(black_box(src), black_box(dst.as_mut_slice()).as_out())
                            .unwrap();
                        black_box(encoded.len());
                    })
                },
            );
        }
    }

    #[cfg(not(feature = "parallel"))]
    let _ = c;
}

criterion_group!(
    benches,
    bench_encode,
    bench_decode,
    bench_check,
    bench_forgiving_decode,
    bench_forgiving_decode_whitespace,
    bench_encode_parallel_4
);
criterion_main!(benches);
