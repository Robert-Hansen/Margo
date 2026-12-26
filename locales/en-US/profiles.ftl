### Profiles and the rules that switch them.

## Conditions

profiles-app-running = App is open
profiles-app-focused = App is in front
profiles-window-title = Title of any window
profiles-app-not-running = App is closed
profiles-focused-title = Title of the window in front
profiles-contains = Contains
profiles-starts-with = Starts with
profiles-ends-with = Ends with
profiles-exact-title = Exact title
profiles-regex = Regex

## Mistakes in an expression

profiles-regex-too-long = Shorten the expression to 1,024 bytes or fewer.
profiles-regex-open-group = Add a closing parenthesis ) to finish the group.
profiles-regex-open-set = Add a closing bracket ] to finish the set.
profiles-regex-extra = Remove the extra ) or add a matching (.
profiles-regex-nothing-to-repeat = Put text before * or +, or use .* for any text.
profiles-regex-too-hard = This expression is too much work. Make it simpler.
profiles-regex-wrong = Check the expression.

## Menu of the tray icon

profiles-automatic-switching = Automatic switching

## Making and removing

profiles-copy = { $name } copy
profiles-imported = Imported
profiles-not-created = Could not create profile
profiles-no-default = Default profile unavailable
profiles-deleted = Profile deleted
profiles-files-remain = Profile removed, but some files remain
profiles-remove-rule-question = Remove this rule?
profiles-remove-rule = Remove rule
profiles-rule-removed = Rule removed
profiles-delete-question = Delete profile?
profiles-delete-help = Its screens, widgets, rules and shortcut will be removed.
profiles-delete = Delete profile
profiles-new = New profile
profiles-duplicate = Duplicate profile
profiles-rename = Rename profile
profiles-import = Import profile
profiles-name = Profile name
profiles-name-unique = Use a unique name of up to 32 characters.
profiles-name-help = Choose a name of up to 32 characters.
profiles-create = Create
profiles-name-needed = Enter a unique profile name

## A rule

profiles-switch-to-profile = Switch to profile
profiles-match = Match
profiles-regex-example = Example: Zoom|Teams
profiles-enter-title = Enter title text
profiles-enter-app = File name of the app
profiles-open-windows = Open windows
profiles-running-apps = Running applications
profiles-choose-window = Choose window
profiles-choose-app = Choose app
profiles-search-windows = Search window titles
profiles-search-apps = Search running apps
profiles-save-rule = Save rule
profiles-add-rule = Add rule
profiles-incomplete = Complete the conditions and choose a profile
profiles-regex-help = Zoom|Teams matches either word.  .* matches any text.
profiles-regex-ends = Use ^ for the start and $ for the end of a title.
profiles-try-example = Try example
profiles-no-window = No open windows match
profiles-windows =
    { $count ->
        [one] 1 open window matches
       *[other] { $count } open windows match
    }
profiles-regex-invalid = Invalid regex · { $msg }
profiles-running-help = Stays active while the app runs, even when you switch windows.
profiles-not-running-help = Matches whenever the app is closed. Put this below more specific rules.
profiles-focused-help = Applies only when this app is in the foreground.
profiles-title-help = Matches any visible window title. Capitalization is ignored by default.
profiles-focused-title-help = Only the window in front counts. The preview checks all open windows.
profiles-edit-rule = Edit rule
profiles-new-rule = New rule
profiles-match-label = Match
profiles-all = All
profiles-any = Any
profiles-add-condition = +  Condition
profiles-condition = Condition { $number }
profiles-remove-condition = Remove condition
profiles-needs-value = Needs a valid value
profiles-empty-condition = Empty condition
profiles-edit-condition = Edit condition { $number }
profiles-any-help = At least one condition must match.
profiles-all-help = Every condition must match at the same time.
profiles-other-first = Rule { $number } takes priority.
profiles-this-first = This rule takes priority.
profiles-same-conditions = Same conditions as rule { $number }. { $winner }
profiles-switch-to = Switch to
profiles-rule-moved = Rule moved

## The list of rules

profiles-priority = Priority { $number }
profiles-priority-help = Priority { $number }. Move rule with Up and Down
profiles-drag-help = Drag or press ↑ or ↓ to change priority
profiles-default-profile = { "   " }·   Default profile
profiles-invalid-saved = Invalid saved profile

## Switching

profiles-not-saved = Could not save profiles
profiles-not-read = Cannot read profiles.json
profiles-no-layout = Profile layout unavailable
profiles-finish-editing = Finish editing before switching

## Files

profiles-export = Export profile

## The page

profiles-active = Active profile
profiles-find = Find a profile
profiles-auto = Auto
profiles-manage = Manage profiles
profiles-actions = Profile actions
profiles-automatic-on-help = Use the first matching rule, or return to the default profile.
profiles-automatic-off-help = Keep the selected profile until you turn this on.
profiles-automatic-words = switch delay seconds
profiles-no-delay = No delay
profiles-delay = Switch delay
profiles-words = rename duplicate delete import export
profiles-rules-words = automatic switching running focused app window title
profiles-resume = Resume automatic switching

## The list in the main window

profiles-chosen-by-you = Chosen by you. Automatic lets the rules choose.
profiles-chosen-by-margo = Chosen by your rules.

## A rule in words

profiles-when = When { $what }
profiles-is-open = { $app } is open
profiles-is-in-front = { $app } is in front
profiles-is-closed = { $app } is closed
profiles-window-has = a window has “{ $text }” in its title
profiles-front-window-has = the window in front has “{ $text }” in its title
profiles-both = { $a } and { $b }
profiles-either = { $a } or { $b }
profiles-to-profile = Profile { $name }
profiles-same-above = A line above waits for the same
profiles-active-now = Active now
profiles-order = When several fit at once, the highest one counts. Drag to change the order.
profiles-otherwise = Otherwise
profiles-otherwise-help = Margo stays on this profile.
profiles-show-all = All profiles
profiles-rules-wait = You chose the profile { $name }, so the rules for other profiles wait.
