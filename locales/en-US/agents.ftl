### Coding agents, such as Claude Code and Codex.

## Before it is set up

agents-help = See what your coding agents do, and answer them here.
agents-port = The agents cannot reach this Margo. Another one may be running: close it.
agents-no-door = The agents cannot reach Margo. The folder .margo in your home folder cannot be written, or its path is too long.

## The list

agents-none = No agent is working
agents-none-help = Start one, and it appears here.
agents-asks-count =
    { $count ->
        [one] 1 waits for you
       *[other] { $count } wait for you
    }
agents-question = Asks you something
agents-calm = Nothing waits
agents-working = Working, { $time }
agents-done = Done { $ago }
agents-failed = Stopped with an error { $ago }
agents-terminal = Waits for you in the terminal

## What an agent asks

agents-asks = { $name } asks
agents-ask-run = May I run this command?
agents-ask-read = May I read this?
agents-ask-write = May I change this file?
agents-ask-search = May I search for this?
agents-ask-web = May I open this address?
agents-ask-other = May I do this?
agents-folder = in the folder { $name }
agents-allow = Allow
agents-deny = Deny
agents-more =
    { $count ->
        [one] 1 more line to read
       *[other] { $count } more lines to read
    }
agents-long = Too long to show here.
agents-to-terminal = Ask in the terminal

## What an agent did

agents-read = Read { $what }
agents-write = Changed { $what }
agents-search = Searched for { $what }
agents-web = Looked at { $what }
agents-no-steps = It has not used any tools yet.

## Limits

agents-limits = What is left
agents-hours = 5 hours
agents-week = This week
agents-again = Full again { $when }

## Settings

agents-claude-help = Adds commands to the settings of Claude Code that tell Margo what your agents do. Agents that are already running need a restart.
agents-codex-help = Adds commands to hooks.json of Codex. Codex then asks you to trust them: type /hooks there.
agents-limits-name = Limits of Claude Code
agents-limits-help = Reads how much of your plan is left from the status line of Claude Code. For subscriptions only.
agents-missing = It has not been used on this computer yet.
agents-broken = Its settings file has a mistake in it, so Margo left it alone.
agents-save = Its settings could not be saved.
agents-taken = Claude Code already has a status line of yours, so Margo left it alone.
