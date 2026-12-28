//! Windows lets a program read notifications with `UserNotificationListener`. Whether it may is
//! up to the person, in the privacy settings of Windows.
use super::*;
use windows::{
    UI::Notifications::{
        KnownNotificationBindings,
        Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Access},
        NotificationKinds, UserNotification,
    },
    core::Result as Answer,
};

/// Windows counts from 1601, in steps of 100 nanoseconds.
const EPOCH: i64 = 11_644_473_600;

fn listener() -> Result<UserNotificationListener, Reach> {
    let access = |l: &UserNotificationListener| {
        let now = l.GetAccessStatus()?;
        if now == Access::Unspecified {
            // If Windows has a question, the person answers it.
            return l.RequestAccessAsync()?.join();
        }
        Ok(now)
    };
    let listener = UserNotificationListener::Current().map_err(|_| Reach::Refused)?;
    match access(&listener) {
        Ok(Access::Allowed) => Ok(listener),
        _ => Err(Reach::Refused),
    }
}

/// Which notifications there are, and what those say that are not known yet.
pub fn read(known: &HashSet<u32>) -> Result<(HashSet<u32>, Vec<Message>), Reach> {
    let listener = listener()?;
    let all = || {
        listener
            .GetNotificationsAsync(NotificationKinds::Toast)?
            .join()
    };
    // A single failure says nothing about the permission.
    let all = all().map_err(|_| Reach::Unknown)?;
    let mut now = HashSet::new();
    let mut new = Vec::new();
    for n in all {
        let Ok(id) = n.Id() else {
            continue;
        };
        now.insert(id);
        // One that went away just now cannot be read any more.
        if !known.contains(&id)
            && let Ok(Some(message)) = say(&n, id)
        {
            new.push(message)
        }
    }
    Ok((now, new))
}

fn say(n: &UserNotification, id: u32) -> Answer<Option<Message>> {
    let toast = KnownNotificationBindings::ToastGeneric()?;
    let binding = n.Notification()?.Visual()?.GetBinding(&toast)?;
    let lines: Vec<_> = binding
        .GetTextElements()?
        .into_iter()
        .filter_map(|line| Some(line.Text().ok()?.to_string_lossy()))
        .collect();
    // Some programs are gone, or never told their name.
    let app = n.AppInfo();
    let name = app
        .as_ref()
        .ok()
        .and_then(|app| app.DisplayInfo().ok()?.DisplayName().ok());
    let opens = app.ok().and_then(|app| app.AppUserModelId().ok());
    let [name, opens] = [name, opens].map(|t| t.map(|t| t.to_string_lossy()).unwrap_or_default());
    let at = n.CreationTime()?.UniversalTime / 10_000_000 - EPOCH;
    Ok(message(id, name, &lines, at, opens))
}

pub fn remove(id: u32) {
    // If it is gone already, there is nothing left to do.
    let _ = UserNotificationListener::Current().and_then(|l| l.RemoveNotification(id));
}
