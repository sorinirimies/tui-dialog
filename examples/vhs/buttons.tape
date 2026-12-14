# Moving the selection between buttons. Run: vhs examples/vhs/buttons.tape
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
Sleep 6s
Tab
Sleep 500ms
Tab
Sleep 500ms
Show
Sleep 1s
Right
Sleep 1s
Left
Sleep 1s
Right
Sleep 1500ms
Type "q"
Sleep 500ms
