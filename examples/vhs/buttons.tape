# Moving the selection between buttons. Run: vhs examples/vhs/buttons.tape
Output examples/vhs/generated/buttons.gif

Set Theme "Catppuccin Mocha"
Set Width 1200
Set Height 500
Set FontSize 14
Set Padding 20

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
