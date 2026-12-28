use std::fmt::Debug;

use blake2::Blake2b512;
use md5::Md5;
use sha1::Sha1;
use sha2::{Sha256, Sha384, Sha512};
use sha3::{Sha3_256, Sha3_512};

use crate::Algorithm;

pub(crate) trait State: Debug + Send {
    fn feed(&mut self, piece: &[u8]);
    fn done(self: Box<Self>) -> Vec<u8>;
    fn copy(&self) -> Box<dyn State>;
}

#[derive(Clone, Debug, Default)]
struct Plain<T>(T);

impl<T: sha2::Digest + Clone + Debug + Default + Send + 'static> State for Plain<T> {
    fn feed(&mut self, piece: &[u8]) {
        sha2::Digest::update(&mut self.0, piece);
    }

    fn done(self: Box<Self>) -> Vec<u8> {
        self.0.finalize().to_vec()
    }

    fn copy(&self) -> Box<dyn State> {
        Box::new(self.clone())
    }
}

impl State for blake3::Hasher {
    fn feed(&mut self, piece: &[u8]) {
        self.update(piece);
    }

    fn done(self: Box<Self>) -> Vec<u8> {
        self.finalize().as_bytes().to_vec()
    }

    fn copy(&self) -> Box<dyn State> {
        Box::new(self.clone())
    }
}

fn plain<T: sha2::Digest + Clone + Debug + Default + Send + 'static>() -> Box<dyn State> {
    Box::new(Plain::<T>::default())
}

fn tree() -> Box<dyn State> {
    Box::<blake3::Hasher>::default()
}

pub(crate) type Start = (Algorithm, u32, fn() -> Box<dyn State>);

// WHY: the middle number is the measured time a byte takes, so that shares finish together
pub(crate) const LANES: [Start; 9] = [
    (Algorithm::Sha256, 8, plain::<Sha256>),
    (Algorithm::Sha384, 20, plain::<Sha384>),
    (Algorithm::Sha512, 20, plain::<Sha512>),
    (Algorithm::Sha3x256, 22, plain::<Sha3_256>),
    (Algorithm::Sha3x512, 42, plain::<Sha3_512>),
    (Algorithm::Blake2b, 20, plain::<Blake2b512>),
    (Algorithm::Blake3, 5, tree),
    (Algorithm::Sha1, 8, plain::<Sha1>),
    (Algorithm::Md5, 22, plain::<Md5>),
];
