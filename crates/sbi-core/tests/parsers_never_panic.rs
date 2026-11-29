//! The parsers that read bytes from the network must answer garbage with an error, never with a panic
//! (an out-of-range slice, an overflow). Deterministic pseudo-random mutations of valid inputs, no extra
//! dependency.

use sbi_core::multipart_related::{MultipartRelated, Part};
use sbi_core::serve::QueryParams;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n.max(1)
    }
}

/// Flips, drops, duplicates and inserts bytes of `seed`.
fn mutate(rng: &mut Lcg, seed: &[u8]) -> Vec<u8> {
    let mut v = seed.to_vec();
    for _ in 0..1 + rng.below(6) {
        if v.is_empty() {
            v.push(rng.next() as u8);
            continue;
        }
        let at = rng.below(v.len());
        match rng.below(5) {
            0 => v[at] = rng.next() as u8,
            1 => {
                v.remove(at);
            }
            2 => v.insert(at, rng.next() as u8),
            3 => v.truncate(at),
            _ => {
                let end = (at + rng.below(12)).min(v.len());
                let chunk = v[at..end].to_vec();
                v.splice(at..at, chunk);
            }
        }
    }
    v
}

#[test]
fn multipart_decode_survives_mangled_messages() {
    let mut msg =
        MultipartRelated::new(Part::new("application/json", r#"{"a":1}"#).with_id("json"));
    msg.push(Part::new("application/vnd.3gpp.ngap", vec![0u8, 1, 2, 13, 10, 45, 45]).with_id("n2"));
    let (ct, body) = msg.encode("bnd").unwrap();
    let mut rng = Lcg(7);
    let mut parsed_ok = 0;
    for _ in 0..30_000 {
        let m = mutate(&mut rng, &body);
        if MultipartRelated::decode(&ct, &m).is_ok() {
            parsed_ok += 1;
        }
        // a mangled content type too
        let c = String::from_utf8_lossy(&mutate(&mut rng, ct.as_bytes())).into_owned();
        let _ = MultipartRelated::decode(&c, &body);
    }
    // the unmutated message still parses, so the loop was exercising real input
    assert_eq!(MultipartRelated::decode(&ct, &body).unwrap().parts.len(), 2);
    assert!(parsed_ok > 0);
}

#[test]
fn query_parsing_survives_mangled_strings() {
    let seed = b"limit=5&tags=a%2Cb&q=x+y&j=%7B%22a%22%3A1%7D&flag&=&&%zz&%";
    let mut rng = Lcg(11);
    for _ in 0..30_000 {
        let m = mutate(&mut rng, seed);
        let text = String::from_utf8_lossy(&m).into_owned();
        let q = QueryParams::parse(Some(&text));
        let _ = q.get::<String>("limit");
        let _ = q.get_csv::<String>("tags");
        let _ = q.get_exploded::<i64>("limit");
        let _ = q.get_json::<serde_json::Value>("j");
    }
}
