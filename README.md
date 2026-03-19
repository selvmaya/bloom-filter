# Bloom-filter demo in Rust

Based on task and Python interface as roughly described here:
https://bloom-filter-assignment.netlify.app/

## How to run

- Install a recent enough (stable) version of Rust (e.g. `rustup update`)
- Run with `cargo r -r -q` (release, quiet/with no build info)

## What I'm using

- `fasthash`'s 32-bit Murmur3 seeded hashing implementation
- `rand`, in order to generate random alphanumeric chars for URLs
- URLhaus's database dump (csv): https://urlhaus.abuse.ch/downloads/csv_recent/

## Details

Running this, you should see that the false-positive rate for random URLs
actually does closely align to the one predicted by the stated algorithm, based
on the URLs provided by URLhaus (ignoring what looks to be floating point
imprecision).

It should also show for many values of `m`, both the predicted and measured
false positive rate is near 1. This is because `m` should be larger than the
filter set. Otherwise, any near-uniform hash distribution of out URL filters
will fill out the bit array of the bloom filter. `k` should for be a fairly
small number, otherwise you will see the hash functions eventually converge on
the same values, even if `m` is fairly large.

## Output

Date (URL fetch): 2026-03-19

```
Count of malicious URLs: 20493
For 0.01 false-positive rate; m: 196426, k: 6
Size of bit array in bytes: 196426
Size of bit array in bytes: 196426
Count of incorrectly flagged urls: 105
Measured incorrect rate: 0.0105, predicted incorrect rate: 0.010143289
Optional task: Experimenting with accuracy for different values of m and k
For m:   1024, k:  1; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   1024, k:  2; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   1024, k:  4; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   1024, k:  8; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   1024, k: 16; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   1024, k: 32; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   1024, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   2048, k:  1; absolute: 10000, measured: 1.00000000, predicted: 0.99995488
For m:   2048, k:  2; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   2048, k:  4; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   2048, k:  8; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   2048, k: 16; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   2048, k: 32; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   2048, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   4096, k:  1; absolute:  9913, measured: 0.99129999, predicted: 0.99328339
For m:   4096, k:  2; absolute:  9993, measured: 0.99930000, predicted: 0.99990976
For m:   4096, k:  4; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   4096, k:  8; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   4096, k: 16; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   4096, k: 32; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   4096, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   8192, k:  1; absolute:  9161, measured: 0.91610003, predicted: 0.91804516
For m:   8192, k:  2; absolute:  9864, measured: 0.98640001, predicted: 0.98661190
For m:   8192, k:  4; absolute:  9996, measured: 0.99959999, predicted: 0.99981952
For m:   8192, k:  8; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   8192, k: 16; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   8192, k: 32; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:   8192, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:  16384, k:  1; absolute:  7135, measured: 0.71350002, predicted: 0.71372247
For m:  16384, k:  2; absolute:  8531, measured: 0.85310000, predicted: 0.84280694
For m:  16384, k:  4; absolute:  9770, measured: 0.97700000, predicted: 0.97340304
For m:  16384, k:  8; absolute: 10000, measured: 1.00000000, predicted: 0.99963909
For m:  16384, k: 16; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:  16384, k: 32; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:  16384, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:  32768, k:  1; absolute:  4672, measured: 0.46720001, predicted: 0.46495086
For m:  32768, k:  2; absolute:  5078, measured: 0.50779998, predicted: 0.50939977
For m:  32768, k:  4; absolute:  7049, measured: 0.70490003, predicted: 0.71032351
For m:  32768, k:  8; absolute:  9417, measured: 0.94169998, predicted: 0.94751346
For m:  32768, k: 16; absolute:  9989, measured: 0.99890000, predicted: 0.99927831
For m:  32768, k: 32; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:  32768, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m:  65536, k:  1; absolute:  2761, measured: 0.27610001, predicted: 0.26852947
For m:  65536, k:  2; absolute:  2169, measured: 0.21690001, predicted: 0.21617930
For m:  65536, k:  4; absolute:  2582, measured: 0.25819999, predicted: 0.25948814
For m:  65536, k:  8; absolute:  5052, measured: 0.50520003, predicted: 0.50455952
For m:  65536, k: 16; absolute:  8986, measured: 0.89859998, predicted: 0.89778173
For m:  65536, k: 32; absolute:  9985, measured: 0.99849999, predicted: 0.99855715
For m:  65536, k: 64; absolute: 10000, measured: 1.00000000, predicted: 1.00000000
For m: 131072, k:  1; absolute:  1488, measured: 0.14880000, predicted: 0.14473951
For m: 131072, k:  2; absolute:   688, measured: 0.06880000, predicted: 0.07210808
For m: 131072, k:  4; absolute:   471, measured: 0.04710000, predicted: 0.04673349
For m: 131072, k:  8; absolute:   707, measured: 0.07070000, predicted: 0.06733409
For m: 131072, k: 16; absolute:  2539, measured: 0.25389999, predicted: 0.25458032
For m: 131072, k: 32; absolute:  8073, measured: 0.80729997, predicted: 0.80601203
For m: 131072, k: 64; absolute:  9979, measured: 0.99790001, predicted: 0.99711639
For m: 262144, k:  1; absolute:   791, measured: 0.07910000, predicted: 0.07519704
For m: 262144, k:  2; absolute:   184, measured: 0.01840000, predicted: 0.02094953
For m: 262144, k:  4; absolute:    52, measured: 0.00520000, predicted: 0.00519958
For m: 262144, k:  8; absolute:    18, measured: 0.00180000, predicted: 0.00218402
For m: 262144, k: 16; absolute:    31, measured: 0.00310000, predicted: 0.00453388
For m: 262144, k: 32; absolute:   574, measured: 0.05740000, predicted: 0.06481114
For m: 262144, k: 64; absolute:  6423, measured: 0.64230001, predicted: 0.64965540
For m: 524288, k:  1; absolute:   394, measured: 0.03940000, predicted: 0.03833324
For m: 524288, k:  2; absolute:    47, measured: 0.00470000, predicted: 0.00565459
For m: 524288, k:  4; absolute:     4, measured: 0.00040000, predicted: 0.00043888
For m: 524288, k:  8; absolute:     1, measured: 0.00010000, predicted: 0.00002704
For m: 524288, k: 16; absolute:     0, measured: 0.00000000, predicted: 0.00000477
For m: 524288, k: 32; absolute:     0, measured: 0.00000000, predicted: 0.00002056
For m: 524288, k: 64; absolute:    48, measured: 0.00480000, predicted: 0.00420048
```
