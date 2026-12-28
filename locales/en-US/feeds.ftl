### Stocks, news, GitHub and other widgets that read from the web.

feeds-choose-symbol = Choose a symbol
feeds-stale = Stale · Refresh failed
feeds-remove-first = Remove a ticker first (8 maximum)

## What each widget asks for

feeds-ask-symbol = Symbol
feeds-ask-pair = Coinbase pair
feeds-ask-currencies = Currency pair
feeds-ask-rss = RSS or Atom URL
feeds-ask-repository = Owner/repo
feeds-ask-package = Package
# Keep the signs | between the tasks.
feeds-ask-tasks = Tasks split by |
feeds-first-tasks = Plan | Code | Review
feeds-ask-note = Note
feeds-first-note = Write a reminder
feeds-ask-calendar = Calendar address (iCal)
feeds-ask-date = Date YYYY-MM-DD

## Messages

feeds-address-start = Use an https:// or webcal:// address
feeds-check-calendar = Check the calendar address
feeds-check-format = Check the source format
feeds-no-calendar = This address is not a calendar
feeds-invalid-rss = Invalid RSS or Atom
feeds-no-headlines = No headlines
feeds-invalid-response = Invalid response
feeds-no-data = No data for this source
feeds-no-answer = No answer. Check your internet
feeds-not-found = Not found. Check the name
feeds-too-often = Asked too often. Margo waits
feeds-broken = The service has a problem

## Values

feeds-delayed = Delayed quote
feeds-stars =
    { $count ->
        [one] { $count } star
       *[other] { $count } stars
    }
feeds-forks =
    { $count ->
        [one] { $count } fork
       *[other] { $count } forks
    }
feeds-no-runs = No runs
feeds-run-success = Passed
feeds-run-failure = Failed
feeds-run-cancelled = Cancelled
feeds-run-skipped = Skipped
feeds-run-timed-out = Took too long
feeds-run-approval = Needs approval
feeds-run-done = Done
feeds-run-stale = Out of date
feeds-run-going = Running
feeds-no-releases = No releases
feeds-no-pulls = No open PRs
feeds-downloads-week = Downloads  ·  Last week

## Looking for a place or a company

feeds-search-company = Search company or ticker
feeds-use-ticker = Use ticker { $typed }
feeds-search-unavailable = Search unavailable

## Settings of a source

feeds-watchlist-empty = Add a symbol to the watchlist first
feeds-watchlist-search = Search to add up to 8
feeds-watchlist-count = { $count } saved · Tap to cycle
feeds-watchlist = Watchlist
feeds-rotate = Rotate quotes
feeds-check = Check { $what }
feeds-other-calendar = Another calendar
feeds-other-calendar-help = Only for this widget. Leave empty to use the one from Connections.
feeds-about-stocks = Yahoo Finance · Quotes may be delayed
feeds-about-crypto = Coinbase · 24-hour change
feeds-about-exchange = Frankfurter · Daily rates
feeds-about-rss = HTTPS feed · Tap to browse
feeds-about-npm = npm · Previous week
feeds-about-repository = GitHub · Public repositories
feeds-about-github = GitHub · Tap to browse
feeds-refresh = Refresh interval

## On the widget

feeds-stocks = Stocks
feeds-add-company = Add a company or ticker
feeds-preview = Source preview
feeds-state-stale = Stale
feeds-state-updating = Updating
feeds-state-fetched = Fetched
feeds-change-delayed = { $change }%  ·  May be delayed
feeds-change-day = { $change }%  ·  24h
