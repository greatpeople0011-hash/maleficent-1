//! Fixed simulation only. Fixture bytes are neither transactions nor signatures.
use maleficent_core::*;
use std::time::{Duration, Instant};

const DEVICE: Device = Device {
    vendor: Vendor::Ledger,
    link: Link::Hid,
    token: 1,
};
struct Fixture;
impl Policy for Fixture {
    fn verify_receive(&self, _: &Account, index: u32, address: &str) -> Result<()> {
        if index == 0 && address == "fixture0" {
            Ok(())
        } else {
            Err(Error::Mismatch)
        }
    }
    fn parse(&self, _: &Account, r: &Request) -> Result<Summary> {
        match r.bytes() {
            [1] => Ok(Summary::Bitcoin {
                recipient: "fixture0".into(),
                sats: 1000,
                fee_sats: 110,
                change: None,
            }),
            [2] => Ok(Summary::Ether {
                to: [7; 20],
                wei: 1000,
                nonce: 1,
                gas_limit: 21000,
                max_fee_per_gas: 20,
                priority_fee_per_gas: 1,
            }),
            _ => Err(Error::Invalid),
        }
    }
    fn verify(&self, _: &Account, r: &Request, response: &[u8]) -> Result<()> {
        if response == r.bytes() {
            Ok(())
        } else {
            Err(Error::Mismatch)
        }
    }
}
enum Reply {
    Echo,
    Fail(Error),
    Substitute,
    CancelLate,
}
struct Fake {
    profile: Profile,
    reply: Reply,
}
impl Fake {
    fn new(reply: Reply) -> Self {
        Self {
            profile: Profile {
                device: DEVICE,
                firmware: None,
                display_address: true,
                hidden_on_device: false,
                clear_btc: true,
                clear_eth: true,
            },
            reply,
        }
    }
    fn session(self, network: Network, mode: AccountMode) -> Result<Session> {
        Session::connect(
            Box::new(self),
            DEVICE,
            network,
            mode,
            Box::new(Fixture),
            &deadline(),
        )
    }
    fn btc(self) -> Result<Session> {
        self.session(Network::BitcoinSignet, AccountMode::Standard)
    }
}
impl Wallet for Fake {
    fn profile(&self) -> &Profile {
        &self.profile
    }
    fn select(&mut self, network: Network, _: AccountMode, _: &Stop) -> Result<Account> {
        Ok(Account {
            network,
            public_key: vec![42],
        })
    }
    fn show_receive_address(&mut self, _: &Account, _: u32, _: &Stop) -> Result<String> {
        Ok("fixture0".into())
    }
    fn sign_on_device(&mut self, _: &Account, r: &Request, stop: &Stop) -> Result<Vec<u8>> {
        match self.reply {
            Reply::Echo => Ok(r.bytes().to_vec()),
            Reply::Fail(e) => Err(e),
            Reply::Substitute => Ok(vec![9]),
            Reply::CancelLate => {
                stop.cancel();
                Ok(r.bytes().to_vec())
            }
        }
    }
}
fn deadline() -> Stop {
    Stop::new(Instant::now() + Duration::from_secs(60))
}
fn simulate(reply: Reply) -> Result<Vec<u8>> {
    let mut session = Fake::new(reply).btc()?;
    session.receive(0, &deadline())?;
    let review = session.review(Request::Psbt(vec![1]), deadline())?;
    if let Summary::Bitcoin {
        recipient,
        sats,
        fee_sats,
        ..
    } = review.summary()
    {
        println!("Fixture | {recipient} | {sats} sat | fee {fee_sats} sat");
    }
    review.approve()
}
fn main() {
    println!("Maleficent 1 | simulation only | no wallet or valid transaction");
    for reply in [
        Reply::Echo,
        Reply::Fail(Error::Rejected),
        Reply::Substitute,
        Reply::CancelLate,
    ] {
        println!(
            "Simulated result = {:?}",
            simulate(reply).map(|_| "accepted fixture")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_btc_fixture() {
        assert_eq!(simulate(Reply::Echo), Ok(vec![1]));
    }
    #[test]
    fn accepts_eth_fixture() {
        let review = Fake::new(Reply::Echo)
            .session(Network::Sepolia, AccountMode::Standard)
            .unwrap()
            .review(Request::Eip1559(vec![2]), deadline())
            .unwrap();
        assert!(matches!(review.summary(), Summary::Ether { wei: 1000, .. }));
        assert_eq!(review.approve(), Ok(vec![2]));
    }
    #[test]
    fn rejects_changed_response() {
        assert_eq!(simulate(Reply::Substitute), Err(Error::Mismatch));
    }
    #[test]
    fn ignores_late_result() {
        assert_eq!(simulate(Reply::CancelLate), Err(Error::Cancelled));
    }
    #[test]
    fn surfaces_terminal_errors() {
        for e in [
            Error::Rejected,
            Error::Disconnected,
            Error::HostSecretRequested,
            Error::Permission,
            Error::Busy,
        ] {
            assert_eq!(simulate(Reply::Fail(e)), Err(e));
        }
    }
    #[test]
    fn no_hidden_fallback() {
        assert!(matches!(
            Fake::new(Reply::Echo).session(Network::Sepolia, AccountMode::HiddenOnDevice),
            Err(Error::Unsupported)
        ));
    }
    #[test]
    fn refuses_blind_signing() {
        let mut f = Fake::new(Reply::Echo);
        f.profile.clear_btc = false;
        assert!(matches!(
            f.btc().unwrap().review(Request::Psbt(vec![1]), deadline()),
            Err(Error::Unsupported)
        ));
    }
    #[test]
    fn rejects_wrong_account_or_summary() {
        for r in [Request::Eip1559(vec![2]), Request::Psbt(vec![2])] {
            assert!(matches!(
                Fake::new(Reply::Echo).btc().unwrap().review(r, deadline()),
                Err(Error::Mismatch)
            ));
        }
    }
    #[test]
    fn rejects_bad_frames() {
        for bytes in [vec![], vec![0], vec![1; MAX_BYTES + 1]] {
            assert!(matches!(
                Fake::new(Reply::Echo)
                    .btc()
                    .unwrap()
                    .review(Request::Psbt(bytes), deadline()),
                Err(Error::Invalid)
            ));
        }
    }
    #[test]
    fn abort_after_review() {
        let stop = deadline();
        let review = Fake::new(Reply::Fail(Error::Rejected))
            .btc()
            .unwrap()
            .review(Request::Psbt(vec![1]), stop.clone())
            .unwrap();
        stop.cancel();
        assert_eq!(review.approve(), Err(Error::Cancelled));
    }
    #[test]
    fn rejects_stale_device() {
        let mut f = Fake::new(Reply::Echo);
        f.profile.device.token += 1;
        assert!(matches!(f.btc(), Err(Error::Mismatch)));
    }
    #[test]
    fn rejects_wrong_receive_address() {
        assert_eq!(
            Fake::new(Reply::Echo)
                .btc()
                .unwrap()
                .receive(1, &deadline()),
            Err(Error::Mismatch)
        );
    }
}
