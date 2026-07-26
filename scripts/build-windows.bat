@echo off
REM Native Windows build for FrAPI (64-bit Intel, MSVC toolchain) + zip.
REM
REM Embeds the icon + version metadata via winres (see build.rs), using the
REM Windows SDK resource compiler that ships with the MSVC toolchain.
REM
REM Output: dist\<version>\frapi_windows.zip   (contains FrAPI.exe)
REM
REM Prerequisites:
REM   - Rust with the MSVC toolchain (the rustup default on Windows).
REM   - Visual Studio Build Tools (for the linker + rc.exe).

setlocal

REM Windows-only cargo config, passed explicitly with --config so it is not
REM auto-discovered and the other build scripts don't use it. %~dp0 is this
REM script's folder (with a trailing backslash), resolved before the cd below.
set CARGO_CONFIG=%~dp0cargo-windows.toml

REM Must match `target-dir` in cargo-windows.toml (bat can't read TOML).
set TARGET_ROOT=C:\rust-project\cargo_targets\frapi3

REM Repo root = parent of this script's folder.
cd /d "%~dp0.."

set TARGET=x86_64-pc-windows-msvc

REM App version, read from Cargo.toml's `version = "…"` line (~a strips quotes).
for /f "usebackq tokens=2 delims== " %%a in (`findstr /b /c:"version = " Cargo.toml`) do set VERSION=%%~a
set ARCH=x86
set DIST=dist\%VERSION%
set ZIP=%DIST%\frapi_windows_%ARCH%.zip

echo ==^> Building FrAPI %VERSION% for %TARGET%
rustup target add %TARGET% >nul 2>&1
cargo build --release --target %TARGET% --config "%CARGO_CONFIG%"
if errorlevel 1 exit /b 1

echo ==^> Zipping %ZIP%
if not exist "%DIST%" mkdir "%DIST%"
if exist "%ZIP%" del /q "%ZIP%"
powershell -NoProfile -Command "Compress-Archive -Path '%TARGET_ROOT%\%TARGET%\release\FrAPI.exe' -DestinationPath '%ZIP%' -Force"
if errorlevel 1 exit /b 1

echo ==^> Done: %ZIP%
endlocal
