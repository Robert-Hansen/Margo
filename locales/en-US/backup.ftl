### The page Backup: saving screens and profiles to a file, and bringing them back.

## What to save

backup-question = What do you want to save?
backup-everything = Everything
backup-some = Only some screens
backup-save = Save backup
backup-save-screens =
    { $count ->
        [one] Save 1 screen
       *[other] Save { $count } screens
    }
# A number of screens, such as "5 screens, in use now".
backup-in-use = { $text }, in use now
backup-open-now = Open now
backup-unreadable = Cannot be read
backup-about-profiles =
    { $count ->
        [one] Your profile with its screens and rules, your settings and shortcuts.
       *[other] All { $count } profiles with their screens and rules, your settings and shortcuts.
    }
backup-about-one = Every screen, plus your settings, appearance and shortcuts.
backup-no-passwords = Passwords and sign-ins are never in the file.
backup-chosen = { $chosen } of { $count } screens chosen
backup-part = { $chosen } of { $count }
backup-choose-all = Choose all
backup-about-screens = Only these screens, to share or to use on another computer.
backup-left-out = Your own pictures, videos, notes, lists, timers and links are left out.
backup-saved = Backup saved
backup-no-dialog = Could not open the window to choose a file

## Bringing back

backup-bring-back = Bring back
backup-open = Open a file
backup-open-help = Look inside first, then choose what to add, or replace everything.
backup-copies-help = Margo copies everything before each update, and before you replace everything. The newest two stay.
backup-no-copies = No copies yet. The first one is made at your next update, or when you replace everything.

## What is inside a file

backup-take = What should Margo take from this file?
backup-file = { $name }, saved { $day } { $year }.
backup-file-undated = { $name }.
backup-profiles =
    { $count ->
        [one] 1 profile
       *[other] { $count } profiles
    }
# Both are numbers, such as "3 profiles, 14 screens."
backup-holds = { $profiles }, { $screens }.
backup-holds-screens = { $screens }.
backup-from-one = { $screens } from one profile.
backup-add-profiles = Add profiles
backup-add-screens = Add screens
backup-replace = Replace everything
backup-replace-profile = Replace a profile
backup-replace-named = Replace { $name }
backup-add-profiles-help = They become new profiles, and yours stay as they are. Their switching rules come along, below your own. A name you already use gets a number, such as Work 2.
backup-add-count =
    { $count ->
        [one] Add 1 profile
       *[other] Add { $count } profiles
    }
backup-choose-profile = Choose a profile
backup-add-screens-help = They go into { $name }, the profile in use now, after the screens you have there. Nothing you have changes.
backup-add-screens-one = They go after the screens you have. Nothing you have changes.
backup-add-screens-count =
    { $count ->
        [one] Add 1 screen
       *[other] Add { $count } screens
    }
backup-replaces =
    { $mine ->
        [one] This replaces your profile
       *[other] This replaces all { $mine } of your profiles
    } { $count ->
        [one] with the one in the file,
       *[other] with the { $count } in the file,
    } including screens, rules, settings and shortcuts. Margo restarts, and your widgets are hidden until you show them again. Only restore backups you trust.
backup-replaces-one = This older file holds one profile. It replaces the screens and look of { $name }, the profile in use now. Your other profiles stay. Margo restarts, and your widgets are hidden until you show them again. Only restore backups you trust.
backup-keeps-copy = Margo first keeps a copy of what you have now under Automatic copies, so you can go back.
backup-missing =
    { $count ->
        [one] 1 picture or video is not on this computer. Its widget comes along empty, and you can choose a new file in the settings of the widget.
       *[other] { $count } pictures and videos are not on this computer. Their widgets come along empty, and you can choose new files in the settings of each widget.
    }
backup-left =
    { $count ->
        [one] 1 widget comes along empty. Files with only some screens leave out pictures, notes, lists, timers and links.
       *[other] { $count } widgets come along empty. Files with only some screens leave out pictures, notes, lists, timers and links.
    }
backup-buttons =
    { $count ->
        [one] 1 button that opens an app, presses a shortcut or joins a channel has to be set up again. A file never brings these along.
       *[other] { $count } buttons that open apps, press shortcuts or join channels have to be set up again. A file never brings these along.
    }

## Files that cannot be used

backup-bad = Margo cannot read this file
backup-not-margo = { $name } is not a Margo backup, or it is damaged.
backup-damaged = { $name } is a Margo backup, but a part of it is damaged.
backup-too-large = { $name } is too large to be a Margo backup.
backup-unreadable-help = { $name } could not be opened. It may have been moved, or another program uses it.
backup-newer = This file is from a newer Margo
backup-newer-help = It was saved with Margo { $version } and you have { $current }. Update Margo, then open the file again.
backup-newer-unnamed = Update Margo, then open the file again.
backup-nothing-changed = Nothing was changed.
backup-another-file = Choose another file
backup-go-updates = Go to Updates

## What happened

backup-not-saved = The backup was not saved
backup-not-saved-help = Margo cannot write to that folder, or the disk is full. Your screens are fine.
backup-another-place = Choose another place
backup-damaged-profile = { $name } cannot be read
backup-damaged-profile-help = Nothing was saved, because that profile would be missing. You can still save screens from the others, or restore an automatic copy.
backup-no-list = Your list of profiles cannot be read
backup-no-list-help = Nothing was saved. You can restore an automatic copy.
backup-copy-failed-help = Nothing was changed. You can still use another copy, or open a backup file.
backup-not-replaced = Nothing was replaced
backup-not-replaced-help = Everything is as before. The disk may be full.
backup-busy = An update comes first
backup-busy-help = Nothing was changed, and the update still waits. Restart Margo to finish it, then try again.
backup-not-added = Nothing was added
backup-not-added-help = Margo cannot write its settings, or the disk is full. Everything is as before.
backup-not-undone = Not everything could be undone
backup-not-undone-help = Margo cannot write its settings, or the disk is full.
backup-profiles-added =
    { $count ->
        [one] 1 profile added
       *[other] { $count } profiles added
    }
backup-screens-added =
    { $count ->
        [one] 1 screen added
       *[other] { $count } screens added
    }
backup-replaced = Your backup is in place
backup-undone = Undone
