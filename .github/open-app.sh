#!/bin/bash
# Opens the finished app for a few seconds. Fails if it closes by itself.
set -e
case "$RUNNER_OS" in
  macOS) app=target/universal-apple-darwin/release/bundle/macos/"SpareSeat.app"/Contents/MacOS/spareseat; shot() { screencapture -x picture.png; } ;;
  Windows) app=target/release/spareseat.exe
    shot() { powershell -Command 'Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $b=[Windows.Forms.Screen]::PrimaryScreen.Bounds; $i=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size); $i.Save("$pwd\picture.png")'; } ;;
  *) app=target/release/spareseat; Xvfb :9 -screen 0 1080x760x24 & export DISPLAY=:9; sleep 2; shot() { import -window root picture.png; } ;;
esac
"$app" &
id=$!
sleep 20
shot
kill -0 $id
kill $id
