# Validation, password strength and a form. Run: vhs examples/vhs/forms.tape
Output examples/vhs/generated/forms.gif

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
Tab 15
Sleep 800ms
Type@120ms "hunter2"
Sleep 900ms
Type@120ms "-Horse-9"
Sleep 900ms
Down
Type@120ms "hunter2-Horse"
Sleep 1200ms
Type@120ms "-9"
Sleep 1200ms
Ctrl+R
Sleep 1500ms
Ctrl+R
Tab
Sleep 600ms
Backspace 3
Type@120ms "ad"
Sleep 900ms
Type@120ms "a"
Sleep 400ms
Down
Type@120ms "my host/x"
Sleep 1800ms
Escape
Sleep 300ms
