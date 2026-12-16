use std::{env, fs::{self, OpenOptions}, io::Write, path::PathBuf, process::{Command, Stdio}};

const WINDOW: &str = r#"Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$form = New-Object Windows.Forms.Form
$form.Text = 'Leanview'
$form.Width = 1100; $form.Height = 760
$form.StartPosition = 'CenterScreen'
$bar = New-Object Windows.Forms.Panel
$bar.Dock = 'Top'; $bar.Height = 48
$address = New-Object Windows.Forms.TextBox
$address.Location = New-Object Drawing.Point(12,11); $address.Width = 940; $address.Anchor = 'Top,Left,Right'
$go = New-Object Windows.Forms.Button
$go.Text = 'Go'; $go.Location = New-Object Drawing.Point(960,9); $go.Width = 90; $go.Anchor = 'Top,Right'
$bar.Controls.Add($address); $bar.Controls.Add($go); $form.Controls.Add($bar)
$browser = New-Object -ComObject Shell.Explorer.2
$browser.Silent = $true
$hostPanel = New-Object Windows.Forms.Panel
$hostPanel.Dock = 'Fill'; $form.Controls.Add($hostPanel); $hostPanel.Controls.Add($browser)
$browser.Dock = 'Fill'
function Navigate { $s=$address.Text.Trim(); if (!$s) { return }; if ($s -notmatch '^https?://') { if ($s -match '\s') { $s='https://www.google.com/search?q='+[uri]::EscapeDataString($s) } else { $s='https://'+$s } }; $browser.Navigate($s) }
$go.Add_Click({ Navigate })
$address.Add_KeyDown({ if ($_.KeyCode -eq 'Enter') { Navigate } })
$form.Add_Shown({ $address.Text=$env:LEANVIEW_URL; Navigate; $address.SelectAll() })
[void]$form.ShowDialog()
"#;

fn main() {
    let target = env::args().skip(1).collect::<Vec<_>>().join(" ");
    let profile = env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir).join("Leanview");
    let _ = fs::create_dir_all(&profile);
    if !target.is_empty() {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(profile.join("history.txt")) {
            let _ = writeln!(f, "{}", target.replace(['\\r','\\n'], " "));
        }
    }
    let mut child = Command::new("powershell.exe")
        .args(["-NoLogo", "-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-Command", WINDOW])
        .env("LEANVIEW_URL", if target.is_empty() { "https://www.google.com" } else { &target })
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().expect("Could not launch the Windows browser window");
    let _ = child.wait();
}
