#!/bin/sh
./build-for-windows.sh &&
cp target/x86_64-pc-windows-msvc/debug/idk.exe . &&
exec ./idk.exe "$@"