### The page Themes.

themes-choose = Choose how this screen looks
themes-screens =
    { $count ->
        [one] { $count } screen
       *[other] { $count } screens
    }
themes-use-on = Use { $theme } on
themes-help = Your widgets stay where they are. Only the look changes.
themes-all-screens = All screens
themes-in-use = In use
themes-choose-screen = Choose a screen
themes-apply =
    { $count ->
        [one] Apply to 1 screen
       *[other] Apply to { $count } screens
    }
themes-motion = Motion in all themes
themes-animated = Animated
themes-static = Static
themes-motion-words = animation movement still
# How often the display is drawn. The choices are numbers, and "Full" for as often as the monitor can.
themes-rate = Pictures per second
themes-rate-full = Full
themes-rate-words = fps hz hertz refresh rate frames processor load performance
themes-chooser = Screens with this theme
themes-chooser-words = apply use on

## The page

# The theme and the screen, or how many screens.
themes-is-on = { $theme } is on { $screen }
