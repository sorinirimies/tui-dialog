# Moving the button selection. Run: vhs examples/vhs/buttons.tape
Output examples/vhs/generated/buttons.gif

Set Theme "Catppuccin Mocha"
Set Width 800
Set Height 400
Set FontSize 13
Set Padding 12
Set Framerate 15

Hide
Type "cargo run -q --example gallery"
Enter
Sleep 5s
Show
Tab 2
Sleep 1s
Right
Sleep 900ms
Left
Sleep 900ms
Right
Sleep 1200ms
Escape
Sleep 300ms
