//! This host's copy of the ledger of a drive's account, read through weir's
//! one reader (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool). It lies
//! beside the drives' stores and stays there, so each head that it takes
//! extends the last one that it took.

use tokio::time::Instant;
use weir_attach::{read_attachment, HeadWords};
use weir_ledger::{Ledger, Words};
use weir_resident::store::{DriveId, OpenError, OpenStore};

use super::hold::{AGAIN, WAIT};
use super::open::{build, folders, labels, Stores, HOST_CALLS_WORD};

/// The domain of each signed head of the cloud's.
const HEADS_DOMAIN: &str = "boomdrive.dev";

/// The ledger of the account that holds `drive`, up to the head that the cloud
/// signs now.
pub fn read(stores: &Stores, drive: &DriveId) -> Result<Ledger, String> {
    let host_toml = stores
        .accounts
        .naming(drive)
        .ok_or_else(|| format!("no account holds the drive {}", drive.as_str()))?;
    let account = read_attachment(&host_toml)
        .map_err(|why| why.to_string())?
        .ok_or_else(|| format!("{} is gone", host_toml.display()))?
        .account_id;
    stores.block_on(async {
        let copy = opened(stores, drive, &account).await?;
        let read = taken(stores, &copy).await;
        // A lock left on the copy is waited for at its next opening.
        let _ = copy.shut().await;
        read
    })
}

/// Opens the copy, trying again while another command holds it.
async fn opened(stores: &Stores, drive: &DriveId, account: &str) -> Result<OpenStore, String> {
    let until = Instant::now() + WAIT;
    loop {
        let mut opening = weir_ledger::opening(&folders(&stores.state), account, build());
        opening.attached = stores.accounts.attached(drive);
        let stop = stores.stop().child_token();
        match weir_resident::store::open(opening, stores.tasks(), stop).await {
            Err(OpenError::Held(_)) if Instant::now() < until => tokio::time::sleep(AGAIN).await,
            opened => return opened.map_err(|why| why.to_string()),
        }
    }
}

/// The read of `copy` once it has taken the cloud's head.
async fn taken(stores: &Stores, copy: &OpenStore) -> Result<Ledger, String> {
    let heads = HeadWords::new(HEADS_DOMAIN, HOST_CALLS_WORD).map_err(|why| why.to_string())?;
    let words = Words::new(heads, labels());
    copy.take_ledger_head(words.head(), stores.pull_wait())
        .await
        .map_err(|why| why.to_string())?;
    Ledger::read(copy, &words).map_err(|why| format!("the account's ledger does not read: {why:?}"))
}
