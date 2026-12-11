@echo off
cd /d "%~dp0"
cargo run --release --bin asterive
if errorlevel 1 pause
