use bitcoin::base58;
use bitcoin::bip32::{Xpriv, Xpub};

use crate::constant::{
    VERSION_MAGIC_TPRV, VERSION_MAGIC_TPUB, VERSION_MAGIC_UPRV, VERSION_MAGIC_UPRV_MULTISIG,
    VERSION_MAGIC_UPUB, VERSION_MAGIC_UPUB_MULTISIG, VERSION_MAGIC_VPRV,
    VERSION_MAGIC_VPRV_MULTISIG, VERSION_MAGIC_VPUB, VERSION_MAGIC_VPUB_MULTISIG,
    VERSION_MAGIC_XPRV, VERSION_MAGIC_XPUB, VERSION_MAGIC_YPRV, VERSION_MAGIC_YPRV_MULTISIG,
    VERSION_MAGIC_YPUB, VERSION_MAGIC_YPUB_MULTISIG, VERSION_MAGIC_ZPRV,
    VERSION_MAGIC_ZPRV_MULTISIG, VERSION_MAGIC_ZPUB, VERSION_MAGIC_ZPUB_MULTISIG,
};
use crate::error::Error;
use crate::traits::FromSlip132;

/// Decode the extended key and returns the prefix bytes
fn decode_extended_key(key: &str) -> Result<(Vec<u8>, [u8; 4]), Error> {
    // Decode extended key
    let data: Vec<u8> = base58::decode_check(key)?;

    // Check if the prefix is not present
    if data.len() < 4 {
        return Err(Error::MissingPrefix);
    }

    // Extract the prefix
    let mut prefix: [u8; 4] = [0u8; 4];
    prefix.copy_from_slice(&data[0..4]);

    Ok((data, prefix))
}

impl FromSlip132 for Xpub {
    fn from_slip132(key: &str) -> Result<Self, Error>
    where
        Self: Sized,
    {
        // Decode extended key
        let (mut data, prefix): (Vec<u8>, [u8; 4]) = decode_extended_key(key)?;

        // Convert the prefix version magic bytes
        let slice: [u8; 4] = match prefix {
            VERSION_MAGIC_XPUB
            | VERSION_MAGIC_YPUB
            | VERSION_MAGIC_ZPUB
            | VERSION_MAGIC_YPUB_MULTISIG
            | VERSION_MAGIC_ZPUB_MULTISIG => VERSION_MAGIC_XPUB,

            VERSION_MAGIC_TPUB
            | VERSION_MAGIC_UPUB
            | VERSION_MAGIC_VPUB
            | VERSION_MAGIC_UPUB_MULTISIG
            | VERSION_MAGIC_VPUB_MULTISIG => VERSION_MAGIC_TPUB,

            _ => return Err(Error::UnknownPrefix),
        };

        // Update the prefix bytes
        data[0..4].copy_from_slice(&slice);

        // Decode the extended key
        Ok(Xpub::decode(&data)?)
    }
}

impl FromSlip132 for Xpriv {
    fn from_slip132(key: &str) -> Result<Self, Error>
    where
        Self: Sized,
    {
        // Decode extended key
        let (mut data, prefix): (Vec<u8>, [u8; 4]) = decode_extended_key(key)?;

        // Convert the prefix version magic bytes
        let slice: [u8; 4] = match prefix {
            VERSION_MAGIC_XPRV
            | VERSION_MAGIC_YPRV
            | VERSION_MAGIC_ZPRV
            | VERSION_MAGIC_YPRV_MULTISIG
            | VERSION_MAGIC_ZPRV_MULTISIG => VERSION_MAGIC_XPRV,

            VERSION_MAGIC_TPRV
            | VERSION_MAGIC_UPRV
            | VERSION_MAGIC_VPRV
            | VERSION_MAGIC_UPRV_MULTISIG
            | VERSION_MAGIC_VPRV_MULTISIG => VERSION_MAGIC_TPRV,

            _ => return Err(Error::UnknownPrefix),
        };

        // Update the prefix bytes
        data[0..4].copy_from_slice(&slice);

        // Decode the extended key
        Ok(Xpriv::decode(&data)?)
    }
}

#[cfg(test)]
mod test {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn xpub_from_slip132() {
        // Mainnet
        let xpub_str = "xpub6BosfCnifzxcJJ1wYuntGJfF2zPJkDeG9ELNHcKNjezuea4tumswN9sH1psMdSVqCMoJC21Bv8usSeqSP4Sp1tLzW7aY59fGn9GCYzx5UTo";
        let xpub = Xpub::from_str(xpub_str).unwrap();
        let ypub_str = "ypub6We8xsTdpgW69bD4PGaWUPkkCxXkgqdm4Lrb51DG7fNnhft8AS3VzDXR32pwdM9kbzv6wVbkNoGRKwT16krpp82bNTGxf4Um3sKqwYoGn8q";
        let ypub_multi = "Ypub6hYE67C5Pe4TaANSKw3VJU6Yvka1uCKMNcWFzGUoVSDCKrT2vqRn5LPLqjnRBnNeqTz5p5bsG1evT74mPz1mxc9GCvPN4TwkwbbiXTy4WMA";
        let zpub_str = "zpub6qUQGY8YyN3ZztQBDdN8gUrFNvgCdTdFyTNorQ79VfkfkmhMR6D4cHBZ4EnXdFog1e2ugyCJqTcyDE4ZpTGqcMiCEnyPEyJFKbPVL9knhKU";
        let zpub_multi = "Zpub72NVPmrzYKbwRTZZAHq7WZC46iiTqpJrHj2UmfNgsSb5NxGGBVbLhQ3Urwk1Bh2aF76tZZCRig1ULPgL7gRnkqps5G5neNmFDKfMv51dh4F";
        assert_eq!(Xpub::from_slip132(xpub_str), Ok(xpub));
        assert_eq!(Xpub::from_slip132(ypub_str), Ok(xpub));
        assert_eq!(Xpub::from_slip132(ypub_multi), Ok(xpub));
        assert_eq!(Xpub::from_slip132(zpub_str), Ok(xpub));
        assert_eq!(Xpub::from_slip132(zpub_multi), Ok(xpub));

        // Testnet
        let tpub_str = "tpubDCBWBScQPGv4a6Co16myUDzcN7Uxjc9KgrvfeANX5ZkoPrjbyzj2WbY7Frx99wT4zGLCobX4TEjv8qL3mvJ3uKoHZiKqkgKWN6rcK3NAdLv";
        let tpub = Xpub::from_str(tpub_str).unwrap();
        let upub_str = "upub5DK5kCmyDxLAkQSb3qS1e3NjX5wxvMfmPtmhwRdibdsGVGdD9oPFVxtrxCzbdiY4ySSswbDWY9rDnnzkDyCmdBJBu6VGKRCoxy5GPFTTwv5";
        let upub_multi = "Upub5QDAsSWQnutYAybxzVtzU7iYEszE8iMMiARNrguFyQhg7TC7vCmXb5knkux5C9kyCuWrpBDdRNEiuxcWXCMimfQrjZbfipforhM8yFdtHZV";
        let vpub_str = "vpub5Y9M3sStNdsebhdhtCDdr8UEh46QryfGK1HvipXbyeF9YNSSQTYp82YzyQxBddBzP5Zgh4p4zpCmg5cJwfcnRQynmSBguL2JEh8umtXSXHN";
        let vpub_multi = "Vpub5j3SB7BKwbS22Go5prgcgCp3Qr8g5LLrdGwbe5o9MR5ZAZ1MArw6D9Qvn7ufC4QtcYdfZepBt2bGoFE5EtmjZu6TbuJ6JjVJ8RQnMkMTT7U";
        assert_eq!(Xpub::from_slip132(tpub_str), Ok(tpub));
        assert_eq!(Xpub::from_slip132(upub_str), Ok(tpub));
        assert_eq!(Xpub::from_slip132(upub_multi), Ok(tpub));
        assert_eq!(Xpub::from_slip132(vpub_str), Ok(tpub));
        assert_eq!(Xpub::from_slip132(vpub_multi), Ok(tpub));
    }

    #[test]
    fn xprv_from_slip132() {
        // Mainnet
        let xprv_str = "xprv9xpXFhFpqdQK5owUStFsuAiWUxYpLkvQn1QmVDumBKTvmmjkNEZgpMYoAaAftt3JVeDhRkvyLvrKathDToUMdz2FqRF7JNavF7uboJWArrw";
        let xprv = Xpriv::from_str(xprv_str).unwrap();
        let yprv_str = "yprvAHenZMvjzJwnw78bHF3W7Fp1evhGHNuuh7vzGcoeZKqopsYyctjFSRCwBn8FtnhDuHLWBEXXobCsUBJnBVtNSDhrhkwXtHQQWqyFBpXETuS";
        let yprv_multi = "YprvAUYsgbfBZGWAMgHyDuWUwL9pNijXVjbW1PafBt5Bw6gDT47tPJ7XXY4rzV5jTDv88kQV3pXegobNbLvYUj3KahpXYE3wHgsQQaF7mkmDXua";
        let zprv_str = "zprvAcV3s2bf8zVGnQKi7bq8KLuWptqiDzuQcETD41hXwLDgsyNCsYtp4Us5Cz5qthM9JvTJvi86GFZRMTvLuCJPETPTa6dxUCDtna2taUzNeUa";
        let zprv_multi = "ZprvAoP8zGL6hx3eCyV64GJ79RFKYgsySMazvW6syGy5K746W9w7dxH69bj11h3KT8a3YPXHoJ8D9TwvUdY7CRTLNwW8QZkMsbgtgJJmANdRWza";
        assert_eq!(Xpriv::from_slip132(xprv_str), Ok(xprv));
        assert_eq!(Xpriv::from_slip132(yprv_str), Ok(xprv));
        assert_eq!(Xpriv::from_slip132(yprv_multi), Ok(xprv));
        assert_eq!(Xpriv::from_slip132(zprv_str), Ok(xprv));
        assert_eq!(Xpriv::from_slip132(zprv_multi), Ok(xprv));

        // Testnet
        let tprv_str = "tprv8fVU32aAEuEPgdB17T7P4pLVo5y2aGxR7ZKtMeLDfHxQZNUqMbuSL6vF5kLKuFRcs5kURrYjWHS83kExb1pJT3HrN4TQxjJyADf2F32kmMf";
        let tprv = Xpriv::from_str(tprv_str).unwrap();
        let uprv_str = "uprv8zKjLhF5PamsXvN7wou1GuRzy47UWtwv2fr793E73JLHcUJ4cG4zxAaP6xHuuA5YGisHBL9Hxwnfw2rXJiEKFGyTEQ9qYe8TRwifdcMUKTP";
        let uprv_multi = "Uprv9BDpTvyWxYLExVXVtUMz6ymogr9jjFdWLwVn4JVeR5AhEeryNfTH3HSJufFPTbJSWBwG3v9QrABB4CUHbwPGPm684sGEx3bTKfzYDSPHHCV";
        let vprv_str = "vprv9K9zeMuzYGKMPDZEnAgdUzXW92FvTWwQwnNKvS7zRJiAfa7HrvEZaEEX8AFVu4jTgMz5vojrRc9DpKU62QeL3Wf46jrG8YwwhfnK26J1Pi6";
        let vprv_multi = "Vprv1CMQ2h95oDkM8omHwD22Go9vqpcjv19x3yLpMZkqw9HAL4kaYU7W2eo4c1HqwNPSVN3wBuqrw5HUiA8z3zHz7cb2QFRfWnUkvYDCHhvLxCW";
        assert_eq!(Xpriv::from_slip132(tprv_str), Ok(tprv));
        assert_eq!(Xpriv::from_slip132(uprv_str), Ok(tprv));
        assert_eq!(Xpriv::from_slip132(uprv_multi), Ok(tprv));
        assert_eq!(Xpriv::from_slip132(vprv_str), Ok(tprv));
        assert_eq!(Xpriv::from_slip132(vprv_multi), Ok(tprv));
    }
}
