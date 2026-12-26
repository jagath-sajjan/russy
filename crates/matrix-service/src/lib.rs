pub mod auth;
pub mod chat;
pub mod client;
pub mod community;
mod config;
pub mod crypto;
#[cfg(test)]
mod fixture;
pub mod media;
pub mod sync;
pub mod verification;
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
