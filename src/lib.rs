//! Reference contract only. No vendor protocol, chain parser or cryptography.
#![forbid(unsafe_code)]
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub type Result<T> = std::result::Result<T, Error>;
pub const MAX_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Unsupported,
    HostSecretRequested,
    Rejected,
    Cancelled,
    Deadline,
    Disconnected,
    Busy,
    Permission,
    Invalid,
    Mismatch,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vendor {
    Trezor,
    Ledger,
    Coldcard,
    Keystone,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Link {
    NativeUsb,
    Hid,
    Qr,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Network {
    BitcoinSignet,
    Sepolia,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccountMode {
    Standard,
    HiddenOnDevice,
}

/// Scoped to one discovery generation. Never a USB path or serial number.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Device {
    pub token: u64,
    pub vendor: Vendor,
    pub link: Link,
}
pub struct Profile {
    pub device: Device,
    pub firmware: Option<(u16, u16, u16)>,
    pub display_address: bool,
    pub hidden_on_device: bool,
    pub clear_btc: bool,
    pub clear_eth: bool,
}
#[derive(Clone)]
pub struct Stop {
    cancelled: Arc<AtomicBool>,
    until: Instant,
}
impl Stop {
    pub fn new(until: Instant) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            until,
        }
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release)
    }
    pub fn check(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(Error::Cancelled)
        } else if Instant::now() >= self.until {
            Err(Error::Deadline)
        } else {
            Ok(())
        }
    }
}

/// Use a fixed, documented derivation policy per network. Public data is sensitive.
pub struct Account {
    pub network: Network,
    pub public_key: Vec<u8>,
}
pub enum Request {
    Psbt(Vec<u8>),
    Eip1559(Vec<u8>),
}
impl Request {
    pub fn network(&self) -> Network {
        match self {
            Self::Psbt(_) => Network::BitcoinSignet,
            Self::Eip1559(_) => Network::Sepolia,
        }
    }
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Psbt(b) | Self::Eip1559(b) => b,
        }
    }
}
/// This prototype only models a single recipient and at most one change output.
pub enum Summary {
    Bitcoin {
        recipient: String,
        sats: u64,
        change: Option<(String, u64)>,
        fee_sats: u64,
    },
    Ether {
        to: [u8; 20],
        wei: u128,
        nonce: u64,
        gas_limit: u64,
        max_fee_per_gas: u128,
        priority_fee_per_gas: u128,
    },
}
impl Summary {
    pub fn network(&self) -> Network {
        match self {
            Self::Bitcoin { .. } => Network::BitcoinSignet,
            Self::Ether { .. } => Network::Sepolia,
        }
    }
}
/// Implementations must validate canonical data and independently verify the signed result.
pub trait Policy {
    fn verify_receive(&self, account: &Account, index: u32, address: &str) -> Result<()>;
    fn parse(&self, account: &Account, request: &Request) -> Result<Summary>;
    fn verify(&self, account: &Account, request: &Request, response: &[u8]) -> Result<()>;
}
/// Construct and open inside the worker. Handles need not be Send or Sync.
pub trait Discovery {
    fn enumerate(&mut self, stop: &Stop) -> Result<Vec<Device>>;
    fn open(&mut self, device: Device, stop: &Stop) -> Result<Box<dyn Wallet>>;
}
/// Trusted adapter boundary. Never give this object to a renderer.
pub trait Wallet {
    fn profile(&self) -> &Profile;
    fn select(&mut self, network: Network, mode: AccountMode, stop: &Stop) -> Result<Account>;
    fn show_receive_address(
        &mut self,
        account: &Account,
        index: u32,
        stop: &Stop,
    ) -> Result<String>;
    fn sign_on_device(
        &mut self,
        account: &Account,
        request: &Request,
        stop: &Stop,
    ) -> Result<Vec<u8>>;
}

/// One selected account per session. A terminal signing attempt consumes the session.
pub struct Session {
    wallet: Box<dyn Wallet>,
    account: Account,
    policy: Box<dyn Policy>,
}
impl Session {
    pub fn connect(
        wallet: Box<dyn Wallet>,
        expected: Device,
        network: Network,
        mode: AccountMode,
        policy: Box<dyn Policy>,
        stop: &Stop,
    ) -> Result<Self> {
        let mut wallet = wallet;
        stop.check()?;
        let p = wallet.profile();
        if p.device != expected {
            return Err(Error::Mismatch);
        }
        if !p.display_address || (mode == AccountMode::HiddenOnDevice && !p.hidden_on_device) {
            return Err(Error::Unsupported);
        }
        let account = wallet.select(network, mode, stop)?;
        stop.check()?;
        if account.network != network || account.public_key.is_empty() {
            return Err(Error::Mismatch);
        }
        Ok(Self {
            wallet,
            account,
            policy,
        })
    }
    pub fn receive(&mut self, index: u32, stop: &Stop) -> Result<String> {
        stop.check()?;
        if index >= 1 << 31 {
            return Err(Error::Invalid);
        }
        let address = self
            .wallet
            .show_receive_address(&self.account, index, stop)?;
        stop.check()?;
        if address.is_empty()
            || address.len() > 128
            || !address.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(Error::Invalid);
        }
        self.policy.verify_receive(&self.account, index, &address)?;
        stop.check()?;
        Ok(address)
    }
    pub fn review(self, request: Request, stop: Stop) -> Result<Review> {
        stop.check()?;
        if request.network() != self.account.network {
            return Err(Error::Mismatch);
        }
        let p = self.wallet.profile();
        let supported = match self.account.network {
            Network::BitcoinSignet => p.clear_btc,
            Network::Sepolia => p.clear_eth,
        };
        if !supported {
            return Err(Error::Unsupported);
        }
        if request.bytes().is_empty() || request.bytes().len() > MAX_BYTES {
            return Err(Error::Invalid);
        }
        let summary = self.policy.parse(&self.account, &request)?;
        if summary.network() != request.network() {
            return Err(Error::Mismatch);
        }
        stop.check()?;
        Ok(Review {
            session: self,
            request,
            summary,
            stop,
        })
    }
}

/// Display summary() from this object. Drop to reject. No substitute bytes at approval.
pub struct Review {
    session: Session,
    request: Request,
    summary: Summary,
    stop: Stop,
}
impl Review {
    pub fn summary(&self) -> &Summary {
        &self.summary
    }
    pub fn approve(mut self) -> Result<Vec<u8>> {
        self.stop.check()?;
        let s = &mut self.session;
        let response = s
            .wallet
            .sign_on_device(&s.account, &self.request, &self.stop)?;
        self.stop.check()?;
        if response.is_empty() || response.len() > MAX_BYTES {
            return Err(Error::Invalid);
        }
        s.policy.verify(&s.account, &self.request, &response)?;
        self.stop.check()?;
        Ok(response)
    }
}
