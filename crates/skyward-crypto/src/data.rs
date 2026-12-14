//! Opening the data partition. A phone encrypts the whole of it with a key
//! its storage hardware holds, and encrypts each user's files again with a
//! key only that user's credential leads to. This is the first of the two:
//! what it opens holds every file, with the names and contents of the ones
//! that are a user's own still encrypted.

use crate::encryption::{key_dir, target, Encryption};
use crate::gatekeeper::Gatekeeper;
use crate::keymint::KeyMint;
use crate::keystore::{StoredKey, Unwrap};
use crate::token::Token;
use crate::user::Bound;
use crate::weaver::Weaver;
use anyhow::{Context, Result};
use skyward_binder::driver::Binder;
use skyward_block::fsck::Checked;
use skyward_block::fstab::Entry;
use skyward_block::{dm, mount};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};

/// Where the data partition is mounted, and the name its decrypted form is
/// given among the device-mapper's devices.
pub const MOUNT: &str = "/data";
pub const MAPPED: &str = "userdata";

/// Where the phone keeps the files its users share between apps, a folder
/// for each user, and where the recovery shows the owner's, the way the
/// phone shows them to apps.
pub const SHARED_STORAGE: &str = "/data/media";
pub const SDCARD: &str = "/sdcard";

/// The phone's owner, the first of its users.
const OWNER: u32 = 0;

/// The second space HyperOS keeps: a user of its own, whose files are kept
/// behind the owner's credential. Opening them is a second unlock, behind the
/// one the page asked for, and one that can leave the page waiting; the
/// recovery leaves them closed.
const SECOND_SPACE: u32 = 999;

/// Whether the second space is left shut: it has a screen lock of its own that
/// the phone cannot open, and no credential made up behind the owner's. Both
/// opening the files and clearing the apps' data ask this before they touch
/// user 999, so neither gets stuck on it (2026-12-12).
pub fn leaves_second_space_closed(user: u32, has_lock: bool, has_made_up: bool) -> bool {
    user == SECOND_SPACE && has_lock && !has_made_up
}

/// How far opening the partition has come, in thousandths, so that the page
/// can draw a bar that means something: every point on it is a step of the
/// work that has been passed, not a guess of how long the work should take.
/// The work runs on a thread of its own; the number only ever moves forward,
/// so a bar read from another thread never goes back.
static PROGRESS: AtomicU16 = AtomicU16::new(0);

/// How far opening the partition has come, from none (0) to all of it
/// (1000).
pub fn progress() -> u16 {
    PROGRESS.load(Ordering::Relaxed)
}

/// Say the work has come this far. Never back, whatever order the calls
/// arrive in.
fn at(permille: u16) {
    PROGRESS.fetch_max(permille.min(1000), Ordering::Relaxed);
}

/// Count from the start again, for a page that opens the partition anew.
pub fn rewind() {
    PROGRESS.store(0, Ordering::Relaxed);
}

/// How long a step of the work took, in the kernel log. The page says only
/// that it is at the partition, so a start that feels slow and a phone that
/// is not working are told apart by where the seconds are; the next change
/// then knows which step to take on (2026-11-25).
fn timed<T>(what: &str, work: impl FnOnce() -> Result<T>) -> Result<T> {
    let at = std::time::Instant::now();
    let done = work();
    let _ = skyward_sys::kmsg(&format!("opening the data partition: {what} took {:.3} s", at.elapsed().as_secs_f64()));
    done
}

/// The phone's own table on the data partition.
fn table() -> Result<Vec<Entry>> {
    let entries = skyward_block::fstab::read(MOUNT)?;
    anyhow::ensure!(!entries.is_empty(), "the phone's own table says nothing about {MOUNT}");
    Ok(entries)
}

/// Whether opening the data partition takes the phone's key service: it
/// does where the phone's table has the partition encrypted whole or its
/// files encrypted one by one. A partition the table has in neither way
/// opens on a phone whose key service is not running, and its page is not
/// the one a start needs to show first.
pub fn keyed() -> Result<bool> {
    let entries = table()?;
    Ok(crate::encryption::whole(&entries)?.is_some() || crate::encryption::files(&entries))
}

/// Unwrap the key the phone keeps for its data partition and give the
/// storage hardware the form of it that lasts until the phone is started
/// again.
pub fn storage_key(service: &KeyMint, entry: &Entry, encryption: &Encryption) -> Result<Vec<u8>> {
    hardware_key(service, &key_dir(entry)?, encryption.wrapped)
}

/// The key a directory holds, in the form the storage hardware takes for
/// this start of the phone. A key the hardware holds never appears as
/// itself: what comes back is wrapped again, for this start only.
fn hardware_key(service: &KeyMint, dir: &Path, wrapped: bool) -> Result<Vec<u8>> {
    let stored = StoredKey::load(dir).with_context(|| format!("read the key in {}", dir.display()))?;
    let key = stored.unwrap(Unwrap::Hardware(service)).with_context(|| format!("unwrap the key in {}", dir.display()))?;
    match wrapped {
        true => service.ephemeral_storage_key(&key).with_context(|| format!("make the key in {} usable now", dir.display())),
        false => Ok(key),
    }
}

/// The data partition as [`open`] leaves it.
pub struct Opened {
    /// The device the partition is read and written through, decrypted.
    pub mapped: PathBuf,
    pub filesystem: String,
    /// How the check before mounting ended, where the phone's table asks
    /// for one.
    pub checked: Option<Checked>,
}

/// Open the phone's data partition: unwrap the key it is encrypted with,
/// give that to the storage hardware, check the filesystem where the
/// phone's table asks for it, and mount it writable, as the phone mounts
/// it. The names and contents of each user's own files stay encrypted
/// until that user's key is let in as well. A partition that does not
/// mount leaves no device behind.
fn open(service: &KeyMint) -> Result<Opened> {
    at(80);
    let (entries, mapped) = timed("the key and the device", || map(service))?;
    at(220);
    let mounted = (|| -> Result<(Option<Checked>, String)> {
        // A phone that names the partition once per filesystem it might
        // hold mounts it with the entry of the one it holds.
        let holds = timed("reading the filesystem's name", || skyward_block::probe::filesystem(&mapped))?;
        at(250);
        let entry = entries.iter().find(|e| holds.as_ref() == Some(&e.filesystem)).unwrap_or(&entries[0]);
        std::fs::create_dir_all(MOUNT).with_context(|| format!("make {MOUNT}"))?;
        at(280);
        // Mount it as the phone mounts it, and check it only where that mount
        // is refused. The check fs_mgr runs before every mount walks all of
        // the filesystem's tables, which on a phone's data partition is
        // seconds the page spends showing nothing; a filesystem the kernel
        // takes as it lies needs none of it, and the one it turns away is
        // worth the walk and is mounted again after it.
        let checked = match timed("mounting it", || mount::mount(&mapped, Path::new(MOUNT), &entry.filesystem, &entry.options)) {
            Ok(()) => None,
            Err(refused) => match entry.extras.iter().any(|e| e == "check") {
                true => {
                    let checked = skyward_block::fsck::check(&mapped, &entry.filesystem)?;
                    at(320);
                    mount::mount(&mapped, Path::new(MOUNT), &entry.filesystem, &entry.options)
                        .with_context(|| format!("mount {MOUNT} after the check the mount it refused asked for: {refused:#}"))?;
                    Some(checked)
                }
                false => return Err(refused),
            },
        };
        at(360);
        Ok((checked, entry.filesystem.clone()))
    })();
    match mounted {
        Ok((checked, filesystem)) => Ok(Opened { mapped, filesystem, checked }),
        Err(e) => match dm::status(MAPPED) {
            Ok(Some(_)) => match dm::remove(MAPPED) {
                Ok(()) => Err(e),
                Err(r) => Err(e.context(format!("removing {MAPPED} afterwards failed too: {r:#}"))),
            },
            _ => Err(e),
        },
    }
}

/// Map the data partition decrypted, under the key the phone keeps for it,
/// and give its table's entries, the first the one the key is found by,
/// and the device the filesystem is read and written through.
fn map(service: &KeyMint) -> Result<(Vec<Entry>, PathBuf)> {
    let entries = skyward_block::fstab::read(MOUNT)?;
    let entry = entries.first().with_context(|| format!("the phone's own table says nothing about {MOUNT}"))?;
    let encryption = Encryption::of(entry)?;
    let device = skyward_block::fstab::device(entry)?;
    // A partition whose own filesystem can be read has nothing in front of it:
    // there is no key to unwrap, and no device to put before it.
    if skyward_block::probe::filesystem(Path::new(&device))?.is_some() {
        return Ok((entries, PathBuf::from(device)));
    }
    // A phone that says its data is not encrypted whole: there is no key to
    // unwrap and no device to put before the partition, so the filesystem is
    // read where it lies (2026-11-23, what pudding v0.5.1 calls #62).
    let Some(encryption) = encryption else {
        return Ok((entries, PathBuf::from(device)));
    };
    let key = timed("unwrapping the partition's key", || storage_key(service, entry, &encryption))?;
    let sectors = skyward_block::size_bytes(&device)? / 512;
    let mapped = timed("the device that reads it decrypted", || dm::create(MAPPED, &[target(&device, sectors, &key, &encryption)], false))?;
    Ok((entries, mapped))
}

/// Map the data partition decrypted without mounting it, for its
/// filesystem to be repaired, and give the device it is reached through;
/// [`unmap`] takes it away again. The partition is to be closed.
pub fn map_unmounted(service: &KeyMint) -> Result<PathBuf> {
    anyhow::ensure!(dm::status(MAPPED)?.is_none(), "the data partition is open");
    map(service).map(|(_, mapped)| mapped)
}

/// Take away the mapping [`map_unmounted`] made.
pub fn unmap() -> Result<()> {
    match dm::status(MAPPED)? {
        Some(_) => dm::remove(MAPPED),
        None => Ok(()),
    }
}

/// Show the owner's shared storage at /sdcard; shown already, it stays.
fn show_owner_storage() -> Result<()> {
    let at = Path::new(SDCARD);
    if mount::is_mount_point(at)? {
        return Ok(());
    }
    mount::bind(&Path::new(SHARED_STORAGE).join(OWNER.to_string()), at)
}

/// Close what opening the partition opened, where the recovery opened it:
/// /sdcard, the partition's mount, and the device it is read through.
pub fn close() -> Result<()> {
    for at in [SDCARD, MOUNT] {
        if mount::is_mount_point(Path::new(at))? {
            mount::umount(Path::new(at))?;
        }
    }
    if dm::status(MAPPED)?.is_some() {
        dm::remove(MAPPED)?;
    }
    Ok(())
}

/// A user whose own files are still closed: who, the kind of screen lock
/// they set in the phone's numbering, and whether the phone made their
/// credential up, in which case they open behind the owner and nobody is
/// asked for it. `why` says why such a user did not open behind the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closed {
    pub user: u32,
    pub lock: i32,
    pub made_up: bool,
    pub why: Option<String>,
}

/// The data partition as far as it opens with nothing a user knows.
pub struct Opening {
    /// How it was mounted, where this mounted it rather than an earlier
    /// run of the recovery.
    pub mounted: Option<Opened>,
    /// The users whose own files are still closed, the owner first.
    pub closed: Vec<Closed>,
}

/// Open the data partition as far as it opens with nothing a user knows:
/// mount it where it is not mounted, let in the keys of the files that
/// belong to no one user and of each user's files readable before they
/// sign in, and open the own files of every user who set no screen lock
/// and, behind the owner's, of those whose credential the phone made up.
pub fn open_without_credential(service: &KeyMint) -> Result<Opening> {
    rewind();
    at(40);
    let mounted = match mount::is_mount_point(Path::new(MOUNT))? {
        true => {
            at(360);
            None
        }
        false => Some(open(service)?),
    };
    // A partition that keeps no key for the files readable before anyone signs
    // in is read as the phone's system reads it: every file is open already,
    // and no user is left closed.
    if !Path::new(FILE_MODE).exists() {
        show_owner_storage()?;
        at(700);
        return Ok(Opening { mounted, closed: Vec::new() });
    }
    at(400);
    // The key for the files that belong to no user comes first, and the key for
    // each user's files after it: the folder the users' keys are in is itself
    // kept by the first key, so reading it before that key is in answers
    // ENOENT — which is what running the two at once did on 2026-11-25. The
    // two are 0.13 s together, and the second cannot start before the first.
    timed("the key for the files that belong to no user", || open_shared(service))?;
    at(470);
    let users = timed("the key for each user's files", || open_users(service))?;
    at(520);
    // Each user's own files are opened in turn, the bar moving with them:
    // the owner's files are most of what the page opens.
    let total = users.len().max(1) as u16;
    let mut closed = Vec::new();
    let mut owner = Note::default();
    for (i, user) in users.into_iter().enumerate() {
        let protector = timed(&format!("reading user {user}'s screen lock"), || protector(user))?;
        // The second space is left closed when it keeps a lock of its own and
        // the phone made no credential up behind the owner's; clearing the
        // apps' data asks the same question, so it no longer gets stuck there.
        if leaves_second_space_closed(user, protector.lock.is_some(), made_up(user, &protector.id)) {
            at(520 + (i as u16 + 1) * 160 / total);
            continue;
        }
        match protector.lock {
            None => {
                // A note is only wanted where some user is kept behind this one,
                // and which those are is not known before the loop is done:
                // this one is asked for and kept for the owner.
                let note = timed(&format!("opening user {user}'s own files"), || {
                    open_user_files(service, user, None, None, user == OWNER)
                })?;
                if user == OWNER {
                    owner = note;
                }
            }
            Some(lock) => closed.push(Closed { user, lock: lock.kind, made_up: made_up(user, &protector.id), why: None }),
        }
        at(520 + (i as u16 + 1) * 160 / total);
    }
    at(690);
    let closed = open_made_up(service, closed, &owner);
    at(700);
    Ok(Opening { mounted, closed })
}

/// Open the own files of `user` with what they typed at their screen lock
/// and, where `user` is the owner, of each of `closed` whose credential
/// the phone made up behind theirs; give those still closed. A credential
/// the secure hardware turns down fails as the
/// [`Refused`](crate::refused::Refused) it is.
pub fn unlock(service: &KeyMint, closed: &[Closed], user: u32, credential: &[u8]) -> Result<Vec<Closed>> {
    at(700);
    let rest: Vec<Closed> = closed.iter().filter(|c| c.user != user).cloned().collect();
    // Only a user the phone made a credential up for is opened behind the
    // owner's note, and where there is none the note is not asked for: the
    // secure world counts the secret to write one, which is a tenth of the
    // wait (2026-11-25).
    let note_wanted = user == OWNER && rest.iter().any(|c| c.made_up);
    // Opening a user's own files is the slow half: the credential goes to the
    // secure world, which counts it and hands back the secret behind it.
    let note = timed(&format!("opening user {user}'s files with what was typed"), || {
        open_user_files(service, user, Some(credential), None, note_wanted)
    })?;
    at(900);
    let done = match user == OWNER {
        true => open_made_up(service, rest, &note),
        false => rest,
    };
    at(990);
    Ok(done)
}

/// Open the own files of each of `closed` whose credential the phone made
/// up, behind `owner`, the note the owner's own secret gave; give those
/// still closed, a made-up one with why it did not open. Where the secure
/// world wrote no note, none of them is tried and each is left with why.
fn open_made_up(service: &KeyMint, closed: Vec<Closed>, owner: &Note) -> Vec<Closed> {
    let Some(token) = &owner.token else {
        return closed
            .into_iter()
            .map(|c| match c.made_up {
                true => Closed { why: owner.refused.clone(), ..c },
                false => c,
            })
            .collect();
    };
    closed
        .into_iter()
        .filter_map(|c| match c.made_up {
            false => Some(c),
            true => match open_user_files(service, c.user, None, Some(token), false) {
                Ok(_) => None,
                Err(e) => Some(Closed { why: Some(format!("{e:#}")), ..c }),
            },
        })
        .collect()
}

/// Whether the phone made up the credential of `user`, whose protector is
/// `id`, keeping it behind the owner's.
fn made_up(user: u32, id: &str) -> bool {
    made_up_record(user, id).is_some()
}

/// Where the phone keeps the key for the files that are readable before
/// anyone signs in, and what it says about how those files are encrypted.
const SHARED_KEY: &str = "/data/unencrypted/key";
const SHARED_NAME: &str = "/data/unencrypted/ref";
const FILE_MODE: &str = "/data/unencrypted/mode";

/// Where the phone keeps each user's own keys.
const USER_KEYS: &str = "/data/misc/vold/user_keys";

/// Let in the key for the files that belong to no one user. Until it is
/// in, most of what the data partition holds reads as scrambled names.
fn open_shared(service: &KeyMint) -> Result<[u8; crate::fscrypt::NAME_BYTES]> {
    let mode = std::fs::read_to_string(FILE_MODE).with_context(|| format!("read {FILE_MODE}"))?;
    let wrapped = crate::fscrypt::hardware_wrapped(mode.trim());
    let raw = hardware_key(service, Path::new(SHARED_KEY), wrapped)?;
    let name = crate::fscrypt::add_key(Path::new(MOUNT), &raw, wrapped)?;
    let recorded = crate::fscrypt::recorded_name(Path::new(SHARED_NAME))?;
    if name != recorded {
        anyhow::bail!("the key in {SHARED_KEY} is not the one {SHARED_NAME} names");
    }
    Ok(name)
}

/// Which users the phone keeps keys for, in order.
fn users() -> Result<Vec<u32>> {
    let dir = Path::new(USER_KEYS).join("de");
    let mut users = Vec::new();
    for entry in std::fs::read_dir(&dir).with_context(|| format!("read {}", dir.display()))? {
        let path = entry.with_context(|| format!("read {}", dir.display()))?.path();
        let Some(user) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<u32>().ok()) else { continue };
        users.push(user);
    }
    users.sort_unstable();
    Ok(users)
}

/// Let in the keys for the files of each user that are readable before
/// that user signs in, and give the users they belong to.
fn open_users(service: &KeyMint) -> Result<Vec<u32>> {
    let mode = std::fs::read_to_string(FILE_MODE).with_context(|| format!("read {FILE_MODE}"))?;
    let wrapped = crate::fscrypt::hardware_wrapped(mode.trim());
    let users = users()?;
    for user in &users {
        let dir = Path::new(USER_KEYS).join("de").join(user.to_string());
        let raw = hardware_key(service, &dir, wrapped)?;
        crate::fscrypt::add_key(Path::new(MOUNT), &raw, wrapped)?;
    }
    Ok(users)
}

/// Where a phone keeps what it needs to recover a user's own secret.
const PROTECTORS: &str = "/data/system_de";

/// Read what a user's own credential keeps their secret behind. A phone
/// may keep more than one blob for a user: Android keeps one for each
/// token some part of the phone was given to reach the secret with, and
/// HyperOS, once the owner changes one screen lock for another with a
/// fingerprint enrolled, keeps a second one for a while, so that the
/// credential before can still be used. Which of them the user's current
/// credential opens is the phone's own business, and it writes that down,
/// so this reads it rather than guess.
fn protector(user: u32) -> Result<crate::user::Protector> {
    let dir = blobs(user);
    let mut ids = Vec::new();
    for entry in std::fs::read_dir(&dir).with_context(|| format!("read {}", dir.display()))? {
        let path = entry.with_context(|| format!("read {}", dir.display()))?.path();
        if path.extension().is_some_and(|e| e == "spblob")
            && let Some(id) = path.file_stem().and_then(|s| s.to_str())
        {
            ids.push(id.to_string());
        }
    }
    let id = match crate::locksettings::current_protector(Path::new(crate::locksettings::DATABASE), user)? {
        Some(recorded) => {
            anyhow::ensure!(
                ids.contains(&recorded),
                "the phone keeps user {user}'s secret behind the blob {recorded}, which is not among the {} in {}",
                ids.len(),
                dir.display()
            );
            recorded
        }
        // Where the phone records none, only a blob that is alone is
        // beyond doubt the user's.
        None => match &ids[..] {
            [only] => only.clone(),
            _ => anyhow::bail!(
                "{} holds {} of the user's blobs, and the phone records none of them as the one the user's own credential opens",
                dir.display(),
                ids.len()
            ),
        },
    };
    // What one blob keeps the user's secret behind, read as it lies.
    let build = |id: &str| -> Result<crate::user::Protector> {
        // A user who has set a screen lock has what the phone recorded about
        // it beside the blob; a user who has set none has nothing there.
        let recorded = dir.join(format!("{id}.pwd"));
        let lock = match recorded.exists() {
            true => Some(crate::user::Lock::of(
                &std::fs::read(&recorded).with_context(|| format!("read {}", recorded.display()))?,
            )?),
            false => None,
        };
        // A phone with a weaver records the slot it keeps for the blob; any
        // other keeps the bytes the blob is bound to beside it.
        let slot = dir.join(format!("{id}.weaver"));
        let bound = match slot.exists() {
            true => Bound::Weaver(crate::user::weaver_slot(&std::fs::read(&slot).with_context(|| format!("read {}", slot.display()))?)?),
            false => Bound::Secdiscardable(
                std::fs::read(dir.join(format!("{id}.secdis"))).with_context(|| format!("read what the blob in {} is bound to", dir.display()))?,
            ),
        };
        Ok(crate::user::Protector {
            blob: std::fs::read(dir.join(format!("{id}.spblob"))).with_context(|| format!("read the blob in {}", dir.display()))?,
            bound,
            id: id.to_string(),
            lock,
        })
    };
    let first = build(&id)?;
    // The weaver of a phone that has one lives in its secure element, reached
    // through the phone's own OMAPI service; a recovery runs none of Android's
    // framework, so the blob the lock settings name cannot be opened there even
    // where the weaver's service answers. Android keeps a second blob for the
    // same user bound to the bytes beside it, which the credential service
    // alone opens: that one is taken instead, and opens the same secret with the
    // same credential. A phone whose weaver answers sets that it is used first.
    if matches!(first.bound, Bound::Weaver(_)) && !weaver_first() {
        let other = ids.iter().find(|other| {
            other.as_str() != id.as_str()
                && dir.join(format!("{other}.secdis")).is_file()
                && dir.join(format!("{other}.pwd")).is_file()
        });
        if let Some(other) = other {
            let alt = build(other)?;
            if matches!(alt.bound, Bound::Secdiscardable(_)) {
                return Ok(alt);
            }
        }
    }
    Ok(first)
}

/// Whether the weaver's own slots are used for a phone whose blobs are bound to
/// it: said once by the program that read the configuration, before the data
/// partition is opened.
static WEAVER_FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Says whether the weaver's own slots are used, as the phone's configuration
/// asks. Left unsaid, the other blob is taken.
pub fn use_weaver_first(yes: bool) {
    WEAVER_FIRST.store(yes, std::sync::atomic::Ordering::Relaxed);
}

fn weaver_first() -> bool {
    WEAVER_FIRST.load(std::sync::atomic::Ordering::Relaxed)
}

/// Which of the secure world's slots a user's enrolments sit in. What the
/// user types is enrolled a hundred thousand above their own number,
/// keeping it apart from the enrolments made before phones kept
/// credentials this way; the secret behind it is enrolled under the
/// number itself.
const TYPED_SLOT: u32 = 100_000;

/// What the phone calls the enrolment of a user's own secret, among the
/// blobs it keeps for that user.
const BLOBS: &str = "spblob";
const SECRET_HANDLE: &str = "0000000000000000.handle";

/// Where a user's blobs are.
fn blobs(user: u32) -> PathBuf {
    Path::new(PROTECTORS).join(user.to_string()).join(BLOBS)
}

/// Where a phone keeps the credential it made up itself for a user whose
/// screen lock is the owner's. The file holds a nonce and then the
/// credential, encrypted under a key the owner's own secret guards.
const MADE_UP: &str = "/data/system/users";
const MADE_UP_FILE: &str = "gatekeeper.profile.key";

/// The name the key service keeps that key under, the user's number after
/// it.
const MADE_UP_KEY: &str = "profile_key_name_decrypt_";

/// HyperOS keeps the file beside the blob of the user's protector instead,
/// named after the protector with this ending, and puts the protector's
/// name after the user's number in the key's name too.
const MADE_UP_BESIDE_BLOB: &str = "profile_pwd";

/// The file holding the credential the phone made up for `user`, whose
/// protector is `id`, and the name of the key it is encrypted under: where
/// Android keeps them, or where HyperOS does. `None` where it made none up.
fn made_up_record(user: u32, id: &str) -> Option<(PathBuf, String)> {
    let android = Path::new(MADE_UP).join(user.to_string()).join(MADE_UP_FILE);
    if android.is_file() {
        return Some((android, format!("{MADE_UP_KEY}{user}")));
    }
    let hyperos = blobs(user).join(format!("{id}.{MADE_UP_BESIDE_BLOB}"));
    hyperos.is_file().then(|| (hyperos, format!("{MADE_UP_KEY}{user}.{id}")))
}

/// The credential a phone made up for `user`, whose protector is `id`,
/// where it made one up. A phone does this for the users it keeps beside
/// the owner's own, such as the one that holds a second copy of an app:
/// nobody ever types their credential, so the phone writes one down for
/// itself and keeps it behind the owner's. `owner` is the note the owner's
/// credential gave.
fn made_up_credential(service: &KeyMint, user: u32, id: &str, owner: Option<&Token>) -> Result<Option<Vec<u8>>> {
    let Some((file, alias)) = made_up_record(user, id) else { return Ok(None) };
    let stored = std::fs::read(&file).with_context(|| format!("read {}", file.display()))?;
    if stored.len() < NONCE_BYTES + TAG_BYTES {
        anyhow::bail!("{} is {} bytes, too few to hold a credential", file.display(), stored.len());
    }
    let (nonce, body) = stored.split_at(NONCE_BYTES);
    let held = crate::keystore2::key_blob(Path::new(crate::keystore2::DATABASE), &alias)?;
    let credential = service.gcm_decrypt(&held, &[], nonce, body, owner).with_context(|| {
        format!("open the credential the phone made up for user {user}, which is kept behind the owner's own")
    })?;
    Ok(Some(credential))
}

/// How long the nonce and the check are on everything the key service
/// encrypts.
const NONCE_BYTES: usize = 12;
const TAG_BYTES: usize = 16;

/// Let in the key for a user's own files, and give the note the secure
/// world wrote for the secret behind their credential, which is what the
/// keys the phone keeps for them are guarded by. `credential` is what the
/// user would type at their screen lock; a user who has set none needs
/// none, and a user the phone made one up for needs `owner`, the note the
/// owner's own secret gave. The owner's files open, their shared storage
/// shows at /sdcard. Where `note_wanted` is false no note is asked for and
/// none is given: nothing is opened behind this user's secret, and the
/// secure world counts the secret to write one.
fn open_user_files(service: &KeyMint, user: u32, credential: Option<&[u8]>, owner: Option<&Token>, note_wanted: bool) -> Result<Note> {
    let protector = timed(&format!("reading user {user}'s screen lock"), || protector(user))?;
    let stretched = match &protector.lock {
        Some(lock) => {
            let typed = timed(&format!("reading the credential the phone made up for user {user}"), || made_up_credential(service, user, &protector.id, owner))?;
            let typed = match typed {
                Some(made_up) => made_up,
                None => credential
                    .with_context(|| format!("user {user} has set a screen lock, and their files do not open without it"))?
                    .to_vec(),
            };
            timed("stretching the credential", || lock.stretched(&typed)).context("stretch the credential")?
        }
        None => crate::user::stretched_without_credential(),
    };
    let (secret, note) = timed("having the secure world take the credential", || {
        Ok(match (&protector.bound, &protector.lock) {
            // The weaver checks the credential itself, and gives back the value
            // the secret is bound to only for the right one. The key holding
            // the secret is then guarded by nothing else.
            (Bound::Weaver(slot), _) => {
                let binder = Binder::open()?;
                let weaver = Weaver::open(&binder)?;
                let key = crate::user::weaver_key(&stretched, weaver.config()?.key_bytes)?;
                let value = weaver.read(*slot, &key)?;
                (crate::user::weaver_protector_secret(&stretched, &value), None)
            }
            // The key holding this user's secret is guarded by the screen lock,
            // so the secure world has to be shown the credential itself before
            // it will use that key.
            (Bound::Secdiscardable(secdiscardable), Some(lock)) => {
                let (binder, hardware) = (Binder::open()?, Binder::hardware()?);
                let note = Gatekeeper::open(&binder, &hardware)?.verify(
                    TYPED_SLOT + user,
                    &lock.enrolled,
                    &crate::user::gatekeeper_password(&stretched),
                )?;
                (crate::user::protector_secret(&stretched, secdiscardable), Some(note))
            }
            (Bound::Secdiscardable(secdiscardable), None) => (crate::user::protector_secret(&stretched, secdiscardable), None),
        })
    })?;
    let synthetic_password = timed("opening what the phone holds the user's secret closed with", || {
        let held = crate::keystore2::key_blob(Path::new(crate::keystore2::DATABASE), &protector.key_alias())?;
        let content = crate::user::content(&protector.blob)?;
        if content.len() < NONCE_BYTES + TAG_BYTES {
            anyhow::bail!("the user's blob is too short to hold anything");
        }
        let (nonce, body) = content.split_at(NONCE_BYTES);
        let inner = service
            .gcm_decrypt(&held, &[], nonce, body, note.as_ref())
            .context("open what the secure world holds the user's blob closed with")?;
        crate::user::open_inner(&secret, &inner)
    })?;
    let file_secret = crate::user::file_secret(&synthetic_password);

    timed("letting the user's key in", || {
        let mode = std::fs::read_to_string(FILE_MODE).with_context(|| format!("read {FILE_MODE}"))?;
        let wrapped = crate::fscrypt::hardware_wrapped(mode.trim());
        let dir = Path::new(USER_KEYS).join("ce").join(user.to_string()).join("current");
        let stored = StoredKey::load(&dir).with_context(|| format!("read the key in {}", dir.display()))?;
        let raw = stored.unwrap(Unwrap::<KeyMint>::Secret(&file_secret)).with_context(|| format!("unwrap the key in {}", dir.display()))?;
        let raw = match wrapped {
            true => service.ephemeral_storage_key(&raw).with_context(|| format!("make the key in {} usable now", dir.display()))?,
            false => raw,
        };
        crate::fscrypt::add_key(Path::new(MOUNT), &raw, wrapped)
    })?;
    if user == OWNER {
        show_owner_storage()?;
    }
    match note_wanted {
        true => timed(&format!("the note user {user}'s own secret gives"), || secret_note(user, &synthetic_password)),
        false => Ok(Note::default()),
    }
}

/// What the secure world wrote for a user's own secret, which is what the
/// credentials the phone made up for other users are kept behind. A user
/// whose secret the secure world knows nothing about has none, and so has
/// one whose secure world would write none; the user's own files are open
/// either way, and only the users kept behind this one stay closed.
#[derive(Debug, Default)]
struct Note {
    token: Option<Token>,
    /// Why the secure world wrote none, where it was asked and would not.
    refused: Option<String>,
}

/// Have the secure world check the user's own secret, so the keys the
/// phone keeps for that user can be used.
fn secret_note(user: u32, synthetic_password: &[u8]) -> Result<Note> {
    let handle = blobs(user).join(SECRET_HANDLE);
    if !handle.is_file() {
        return Ok(Note::default());
    }
    let enrolled = std::fs::read(&handle).with_context(|| format!("read {}", handle.display()))?;
    let (binder, hardware) = (Binder::open()?, Binder::hardware()?);
    let password = crate::user::secret_gatekeeper_password(synthetic_password);
    let asked = Gatekeeper::open(&binder, &hardware)
        .and_then(|gatekeeper| gatekeeper.verify(user, &enrolled, &password))
        .with_context(|| format!("have the secure world check the secret behind user {user}'s credential"));
    Ok(match asked {
        Ok(token) => Note { token: Some(token), refused: None },
        Err(e) => Note { token: None, refused: Some(format!("{e:#}")) },
    })
}
