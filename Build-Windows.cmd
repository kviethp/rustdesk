@echo off
setlocal
cd /d "%~dp0" || exit /b 1

set "TOOLS=%LOCALAPPDATA%\RustDeskBuild"
set "PYTHON=%LOCALAPPDATA%\Programs\Python\Python312\python.exe"
set "VCPKG_ROOT=%TOOLS%\vcpkg"
set "VCPKG_DEFAULT_HOST_TRIPLET=x64-windows-static"
set "LIBCLANG_PATH=%ProgramFiles%\LLVM\bin"
set "PATH=%TOOLS%\flutter\bin;%USERPROFILE%\.cargo\bin;%LIBCLANG_PATH%;%PATH%"
set "OUTPUT=flutter\build\windows\x64\runner\Release"

if not exist "%PYTHON%" (
    echo Python 3.12 is missing: "%PYTHON%"
    goto failed
)
if not exist "%TOOLS%\flutter\bin\flutter.bat" (
    echo Flutter is missing: "%TOOLS%\flutter"
    goto failed
)
if not exist "%VCPKG_ROOT%\vcpkg.exe" (
    echo vcpkg is missing: "%VCPKG_ROOT%"
    goto failed
)
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS_INSTALL=%%I"
if not defined VS_INSTALL (
    echo Visual Studio Build Tools with the C++ workload is required.
    goto failed
)
call "%VS_INSTALL%\VC\Auxiliary\Build\vcvars64.bat" || goto failed
if not exist "%LIBCLANG_PATH%\libclang.dll" (
    echo LLVM libclang is missing: "%LIBCLANG_PATH%"
    goto failed
)

set "RUSTUP_TOOLCHAIN=1.75"
if not exist "%USERPROFILE%\.cargo\bin\cargo-expand.exe" (
    cargo install cargo-expand --version 1.0.95 --locked || goto failed
)
if not exist "%USERPROFILE%\.cargo\bin\flutter_rust_bridge_codegen.exe" (
    cargo install flutter_rust_bridge_codegen --version 1.80.1 --features uuid --locked || goto failed
)

if not exist "libs\hbb_common\Cargo.toml" (
    echo The local checkout is missing libs\hbb_common\Cargo.toml.
    goto failed
)
"%VCPKG_ROOT%\vcpkg.exe" install --triplet x64-windows-static "--x-install-root=%VCPKG_ROOT%\installed" || goto failed

pushd flutter || goto failed
call flutter pub get
set "PUB_EXIT=%ERRORLEVEL%"
popd
if not "%PUB_EXIT%"=="0" goto failed

flutter_rust_bridge_codegen --rust-input src/flutter_ffi.rs --dart-output flutter/lib/generated_bridge.dart --c-output flutter/macos/Runner/bridge_generated.h || goto failed
"%PYTHON%" build.py --portable --flutter --skip-portable-pack --hwcodec --vram || goto failed
if not exist "%OUTPUT%\certleap_academy.exe" (
    echo Expected executable is missing from "%OUTPUT%".
    goto failed
)
echo Build succeeded: "%CD%\%OUTPUT%"
if /i not "%~1"=="--no-pause" pause
exit /b 0

:failed
echo Build failed. See the error above.
if /i not "%~1"=="--no-pause" pause
exit /b 1
