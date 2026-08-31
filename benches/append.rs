use base32_simd::{AppendBase32Decode, AppendBase32Encode};
use base64_simd::{AppendBase64Decode, AppendBase64Encode};
use criterion::{black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput};
use hex_simd::{AppendHexDecode, AppendHexEncode, AsciiCase};
use simd_benches::rand_bytes;

const CHUNK_LEN: usize = 48;
const REPEATS: [usize; 3] = [1, 100, 10_000];

pub fn bench_base32_append(c: &mut Criterion) {
    let raw = rand_bytes(CHUNK_LEN);
    let encoded: Vec<u8> = base32_simd::BASE32.encode_type(&raw);

    let mut encode = c.benchmark_group("base32-append-encode");
    for repeats in REPEATS {
        encode.throughput(Throughput::Bytes((raw.len() * repeats) as u64));
        encode.bench_function(BenchmarkId::new("base32-simd/auto", repeats), |b| {
            b.iter_batched(
                Vec::new,
                |mut dst| {
                    for _ in 0..repeats {
                        Vec::append_base32_encode(&base32_simd::BASE32, black_box(&raw), &mut dst);
                    }
                    black_box(dst)
                },
                BatchSize::PerIteration,
            )
        });
    }
    encode.finish();

    let mut decode = c.benchmark_group("base32-append-decode");
    for repeats in REPEATS {
        decode.throughput(Throughput::Bytes((encoded.len() * repeats) as u64));
        decode.bench_function(BenchmarkId::new("base32-simd/auto", repeats), |b| {
            b.iter_batched(
                Vec::new,
                |mut dst| {
                    for _ in 0..repeats {
                        Vec::append_base32_decode(&base32_simd::BASE32, black_box(&encoded), &mut dst).unwrap();
                    }
                    black_box(dst)
                },
                BatchSize::PerIteration,
            )
        });
    }
}

pub fn bench_base64_append(c: &mut Criterion) {
    let raw = rand_bytes(CHUNK_LEN);
    let encoded: Vec<u8> = base64_simd::STANDARD.encode_type(&raw);

    let mut encode = c.benchmark_group("base64-append-encode");
    for repeats in REPEATS {
        encode.throughput(Throughput::Bytes((raw.len() * repeats) as u64));
        encode.bench_function(BenchmarkId::new("base64-simd/auto", repeats), |b| {
            b.iter_batched(
                Vec::new,
                |mut dst| {
                    for _ in 0..repeats {
                        Vec::append_base64_encode(&base64_simd::STANDARD, black_box(&raw), &mut dst);
                    }
                    black_box(dst)
                },
                BatchSize::PerIteration,
            )
        });
    }
    encode.finish();

    let mut decode = c.benchmark_group("base64-append-decode");
    for repeats in REPEATS {
        decode.throughput(Throughput::Bytes((encoded.len() * repeats) as u64));
        decode.bench_function(BenchmarkId::new("base64-simd/auto", repeats), |b| {
            b.iter_batched(
                Vec::new,
                |mut dst| {
                    for _ in 0..repeats {
                        Vec::append_base64_decode(&base64_simd::STANDARD, black_box(&encoded), &mut dst).unwrap();
                    }
                    black_box(dst)
                },
                BatchSize::PerIteration,
            )
        });
    }
}

pub fn bench_hex_append(c: &mut Criterion) {
    let raw = rand_bytes(CHUNK_LEN);
    let encoded: Vec<u8> = hex_simd::encode_type(&raw, AsciiCase::Lower);

    let mut encode = c.benchmark_group("hex-append-encode");
    for repeats in REPEATS {
        encode.throughput(Throughput::Bytes((raw.len() * repeats) as u64));
        encode.bench_function(BenchmarkId::new("hex-simd/auto", repeats), |b| {
            b.iter_batched(
                Vec::new,
                |mut dst| {
                    for _ in 0..repeats {
                        Vec::append_hex_encode(black_box(&raw), &mut dst, AsciiCase::Lower);
                    }
                    black_box(dst)
                },
                BatchSize::PerIteration,
            )
        });
    }
    encode.finish();

    let mut decode = c.benchmark_group("hex-append-decode");
    for repeats in REPEATS {
        decode.throughput(Throughput::Bytes((encoded.len() * repeats) as u64));
        decode.bench_function(BenchmarkId::new("hex-simd/auto", repeats), |b| {
            b.iter_batched(
                Vec::new,
                |mut dst| {
                    for _ in 0..repeats {
                        Vec::append_hex_decode(black_box(&encoded), &mut dst).unwrap();
                    }
                    black_box(dst)
                },
                BatchSize::PerIteration,
            )
        });
    }
}

criterion_group!(benches, bench_base32_append, bench_base64_append, bench_hex_append);
criterion_main!(benches);
