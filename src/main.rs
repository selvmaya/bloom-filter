use rand::prelude::*;
use std::f32;

fn main() {
    let malicious_urls = load_malicious_urls();
    let n = malicious_urls.len();
    println!("Count of malicious URLs: {}", n);
    let (m, k) = optimal_params(n as u32, 0.01);
    println!("For 0.01 false-positive rate; m: {m}, k: {k}");
    let mut filter = Murmur3BloomFilter::init(m as usize, k);
    println!(
        "Size of bit array in bytes: {}",
        size_of_val(filter.bit_array.as_slice())
    );

    // add all hashes
    for url in &malicious_urls {
        filter.add(url);
    }
    println!(
        "Size of bit array in bytes: {}",
        size_of_val(filter.bit_array.as_slice())
    );

    // check all urls found using hashes: no false negatives
    for url in &malicious_urls {
        let contained = filter.contains(url);
        if !contained {
            panic!("{} was not contained!", url);
        }
    }

    // count false positive
    let mut rng = rand::rng();
    let non_database_urls = (0..10_000)
        .map(|_| random_non_database_url(&mut rng, &malicious_urls))
        .collect::<Vec<_>>();
    let incorrectly_flagged_count = non_database_urls
        .iter()
        .filter(|url| filter.contains(url))
        .count();
    println!(
        "Count of incorrectly flagged urls: {}",
        incorrectly_flagged_count
    );
    let measured_incorrect_rate = incorrectly_flagged_count as f32 / 10_000f32;
    let predicted_incorrect_rate = filter.false_positive_rate(n as u32);
    println!("Measured incorrect rate: {measured_incorrect_rate}, predicted incorrect rate: {predicted_incorrect_rate}");

    println!("Optional task: Experimenting with accuracy for different values of m and k");
    for m in (10..=20).map(|i| 2usize.pow(i)) {
        for k in (0..=6).map(|i| 2u32.pow(i)) {
            let mut filter = Murmur3BloomFilter::init(m, k);
            for url in &malicious_urls {
                filter.add(url);
            }
            let incorrectly_flagged_count = non_database_urls
                .iter()
                .filter(|url| filter.contains(url))
                .count();
            let measured_incorrect_rate = incorrectly_flagged_count as f32 / 10_000f32;
            let predicted_incorrect_rate = filter.false_positive_rate(n as u32);
            println!("For m: {m:6}, k: {k:2}; absolute: {incorrectly_flagged_count:5}, measured: {measured_incorrect_rate:.8}, predicted: {predicted_incorrect_rate:.8}");
        }
    }
}

fn random_non_database_url<T: Rng>(rng: &mut T, database_urls: &[String]) -> String {
    let mut url = random_url(rng);
    while database_urls.contains(&url) {
        url = random_url(rng);
    }
    url
}

fn random_url<T: Rng>(rng: &mut T) -> String {
    let scheme = "https";
    let subdomain = "www";
    let second_level_domain = (0..rng.random_range(5..=20))
        .map(|_| rng.sample(rand::distr::Alphanumeric) as char)
        .collect::<String>();
    let tld = (0..rng.random_range(2..=4))
        .map(|_| rng.sample(rand::distr::Alphanumeric) as char)
        .collect::<String>();
    format!("{scheme}://{subdomain}.{second_level_domain}.{tld}")
}

/// Parse the URLhaus CSV format.
/// Return a list of URL strings (skip comment lines starting with #).
fn load_malicious_urls() -> Vec<String> {
    const URL: &str = "https://urlhaus.abuse.ch/downloads/csv_recent/";
    let fetched_text = reqwest::blocking::get(URL)
        .expect("answer")
        .text()
        .expect("contained");
    let filtered_text = fetched_text
        .lines()
        .filter(|line| !line.starts_with("#"))
        .collect::<Vec<&str>>()
        .join("\n");
    let mut csv = csv::Reader::from_reader(filtered_text.as_bytes());
    csv.records()
        .filter_map(|record| record.expect("all valid records").get(2).map(Into::into))
        .collect()
}

/// Given n items and a desired false positive rate,
/// compute optimal m and k.
/// m = -n * ln(p) / (ln 2)^2
/// k = (m/n) * ln 2
fn optimal_params(n: u32, target_fp: f32) -> (u32, u32) {
    let m: u32 = (-(n as f32) * target_fp.ln() / 2f32.ln().powi(2)) as u32;
    let k: u32 = ((m as f32 / n as f32) * 2f32.ln()) as u32;
    (m, k)
}

pub struct Murmur3BloomFilter {
    bit_array: Vec<bool>, // initialized by init function
    seeds: Vec<u32>,
}

impl BloomFilter for Murmur3BloomFilter {
    fn init(m: usize, k: u32) -> Self {
        Self {
            bit_array: vec![false; m],
            // hash functions defined using different seeds.
            seeds: {
                // For this, use extremely naive integer seeds,
                // "uniform" in the sense that they will distribute themselves amongs the full set of possible u32 values.
                let multiples = u32::MAX / k;
                (1..=k).map(|i| multiples * i).collect()
            },
        }
    }

    fn hash(&self, item: &str, seed: u32) -> u32 {
        fasthash::murmur3::hash32_with_seed(item, seed) % (self.bit_array.len() as u32)
    }

    fn add(&mut self, item: &str) {
        // set indexes computed from item and stored seeds to true
        for seed in &self.seeds {
            let index = self.hash(item, *seed);
            self.bit_array[index as usize] = true;
        }
    }

    fn contains(&self, item: &str) -> bool {
        // are all indexes from hashing item with seeds present?
        self.seeds.iter().all(|seed| {
            let index = self.hash(item, *seed);
            self.bit_array[index as usize] // is this index hit?
        })
    }

    fn false_positive_rate(&self, n: u32) -> f32 {
        let m = self.bit_array.len();
        let k = self.seeds.len();

        // https://www.geeksforgeeks.org/python/bloom-filters-introduction-and-python-implementation/
        // 1.0 - (1.0 - (1.0 / m as f32).powi(k * n as i32)).powi(k)

        // via given declaration
        (1.0 - f32::consts::E.powf(-(k as f32) * n as f32 / m as f32)).powi(k as i32)
    }
}

trait BloomFilter {
    /// m: Size of the bit array
    /// k: Number of hash functions
    fn init(m: usize, k: u32) -> Self;

    /// Return an index in [0, m) for the given item and seed.
    /// Use a deterministic hash (e.g., hashlib or mmh3).
    fn hash(&self, item: &str, seed: u32) -> u32;

    /// Set k bits for item
    fn add(&mut self, item: &str);

    /// Return true if all k bits are set (possible match),
    /// false if any bit is zero (definite non-member)
    fn contains(&self, item: &str) -> bool;

    /// Calculate the theoretical FP rate given n items inserted
    /// Formula: (1 - e^(-k*n/m))^k
    fn false_positive_rate(&self, n: u32) -> f32;
}
