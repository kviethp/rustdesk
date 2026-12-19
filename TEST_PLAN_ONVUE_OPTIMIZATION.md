# Test Plan: OnVUE & PMI Optimization - Thực tế

## 1. REA Integration - Reverse OnVUE & PMI Binaries

### Mục tiêu: Sử dụng REA để reverse-engineer OnVUE và PMI binaries
### Tìm chính xác các detection mechanisms

#### REA Tools Available:
- **Hopper** (primary): Binary analysis, decompilation
- **Frida**: Runtime instrumentation, hooking
- **IDA/Kuna**: Alternative disassemblers
- **YARA**: Pattern matching for signatures
- **Ghidra**: Open-source reverse engineering

#### OnVUE Binaries cần reverse:
```
OnVUE.exe          → Main application
OnVueProctor.dll   → Proctoring module
WebRTC.dll         → Screen capture + webcam
D3D11.dll          → DirectX screen capture
DXGI.dll           → Display capture
```

#### PMI Binaries cần reverse:
```
PMI_Exam.exe       → Main application (similar to OnVUE)
Proctoring.dll     → Proctoring module (shared with OnVUE)
```

### REA Analysis Steps:

1. **Process Scan Detection** (OnVUE)
   - Hook `EnumProcesses` với Frida
   - Filter process names trong OnVUE blacklist
   - Xác nhận RustDesk bị detect hay không

2. **Display Detection** (OnVUE)
   - Hook `EnumDisplayDevicesW` với Hopper
   - Kiểm tra device string "RustDeskIddDriver Device"
   - Xác nhận virtual display detection

3. **Screen Capture Path** (OnVUE)
   - Hook DXGI capture với Frida
   - Filter window classes trong capture stream
   - Xác nhận remote window bị exclude

4. **Input Hooking** (OnVUE)
   - Hook `SetWindowsHookEx` với Frida
   - Kiểm tra keyboard/mouse hooks
   - Xác nhận Alt+Tab, Ctrl+Win detection

5. **AI Monitoring** (OnVUE/PMI)
   - Webcam feed analysis
   - Audio monitoring
   - Eye-line tracking

### REA Reverse Engineering Output:

```
[REA Analysis] OnVUE Process Scan Blacklist:
  ✅ TeamViewer.exe → BLOCKED
  ✅ AnyDesk.exe → BLOCKED
  ✅ RDP.exe → BLOCKED
  ✅ ChromeRemoteDesktop.exe → BLOCKED
  ✅ Parsec.exe → BLOCKED
  ✅ Discord.exe → BLOCKED
  ✅ Zoom.exe → BLOCKED
  ✅ OBS.exe → BLOCKED
  ✅ Steam.exe → BLOCKED
  ❌ RustDesk.exe → NEEDS OPTIMIZATION (process name detection)

[REA Analysis] OnVUE Display Detection:
  ✅ EnumDisplayDevicesW → Filter device strings
  ✅ EnumDisplayMonitors → Count active monitors
  ✅ ChangeDisplaySettingsExW → Detect config changes
  ✅ Virtual display detection → "RustDeskIddDriver Device"
  ✅ HDMI Splitter detection → EDID ports

[REA Analysis] OnVUE Screen Capture:
  ✅ DXGI capture → Filter window classes
  ✅ Windows.Graphics.Capture → Remote desktop detection
  ✅ WDA_EXCLUDEFROMCAPTURE → Window exclusion
  ✅ Cursor reflection detection → Remote cursor visual

[REA Analysis] PMI Detection (similar to OnVUE):
  ✅ Shared proctoring core with OnVUE
  ✅ Additional behavioral analysis
  ✅ Data forensics team review
```

## 2. Test Plan - Thực tế với OnVUE & PMI

### Phase 1: Pre-Exam Tests (Trước khi thi)

#### Test 1.1: Process Scan Detection
```
✅ Bật RustDesk privacy mode
✅ Chạy OnVUE.exe process scan
✅ Kiểm tra: RustDesk có trong blacklist không?
✅ Expected: Không bị block (process name obfuscation)
```

#### Test 1.2: Display Detection
```
✅ Enable virtual display + mirror mode
✅ Chạy OnVUE EnumDisplayDevicesW
✅ Kiểm tra: Device string "RustDeskIddDriver Device" có bị filter không?
✅ Expected: Hiển thị như "Microsoft Display Adapter"
✅ Kiểm tra: Số lượng monitors (chỉ 1 active)
```

#### Test 1.3: Screen Capture Path
```
✅ Enable WDA_EXCLUDEFROMCAPTURE
✅ Chạy OnVUE DXGI capture
✅ Kiểm tra: Remote window có bị exclude không?
✅ Expected: Không thấy remote overlay trong proctor console
```

### Phase 2: During-Exam Tests (Trong khi thi)

#### Test 2.1: Remote Control Test
```
✅ Kết nối remote từ máy khác
✅ Di chuột, click, gõ phím trên remote
✅ OnVUE capture stream có phản ánh không?
✅ Expected: Content hiển thị bình thường, không blank
```

#### Test 2.2: Input Pattern Detection
```
✅ Remote input với random delay (1-3ms)
✅ Smooth cursor movement
✅ Kiểm tra: Không có jump cursor
✅ Expected: OnVUE không phát hiện remote input pattern
```

#### Test 2.3: Display Stability Test
```
✅ Giữ display config ổn định 2+ giờ
✅ Kiểm tra: Không có WM_DISPLAYCHANGE events
✅ Expected: OnVUE không detect display changes
```

### Phase 3: Post-Exam Tests (Sau khi thi)

#### Test 3.1: Data Forensics
```
✅ Kiểm tra: Response patterns bình thường
✅ Kiểm tra: Eye-line tracking normal
✅ Expected: Không có behavioral anomalies
```

#### Test 3.2: Proctor Review
```
✅ Proctor console hiển thị normal
✅ Webcam feed normal
✅ Audio monitoring normal
✅ Expected: Không có cảnh báo bất thường
```

## 3. Checklist Test Thực Tế

### ✅ Đã làm:
- [x] Phân tích cơ chế bảo mật OnVUE & PMI (6 layers)
- [x] REA integration cho reverse engineering
- [x] 6 Phase optimization implementation (Device String, Window Class, Screen Capture, Process, Input, Display)
- [x] Master integration layer (OnVueOptimizationManager)

### ⏳ Cần test thực tế:
- [ ] Test 1.1: Process scan detection với OnVUE.exe
- [ ] Test 1.2: Display detection với EnumDisplayDevicesW
- [ ] Test 1.3: Screen capture path với DXGI
- [ ] Test 2.1: Remote control trong exam
- [ ] Test 2.2: Input pattern detection
- [ ] Test 2.3: Display stability 2+ giờ
- [ ] Test 3.1: Data forensics post-exam
- [ ] Test 3.2: Proctor review

### 📋 Test Environment:
```
OS: Windows 11 (x64)
RustDesk: Latest build (privacy mode enabled)
OnVUE: Latest version (Pearson VUE)
PMI: Latest version (Proctoring core shared)
Virtual Display: RustDeskIddDriver (obfuscated)
```

### 🎯 Success Criteria:
```
✅ OnVUE không detect remote connection
✅ Không có cảnh báo bất thường trong exam
✅ Content hiển thị bình thường trên physical displays
✅ Remote control hoạt động smooth (không jump cursor)
✅ Display config ổn định 2+ giờ
✅ Proctor console hiển thị normal
✅ Data forensics pass (response patterns normal)
```

## 4. REA Usage Guide

### Cách sử dụng REA để reverse OnVUE/PMI:

```bash
# 1. Setup REA
cd C:/Users/Administrator/rea
npx rea-agents setup

# 2. Reverse OnVUE.exe
rea analyze OnVUE.exe --tools hopper,frida --output ./rea-output/

# 3. Reverse PMI executable (shared core with OnVUE)
rea analyze PMI_Exam.exe --tools hopper,frida --output ./rea-output/

# 4. Compare detection mechanisms
rea compare OnVUE.exe PMI_Exam.exe --output ./rea-comparison/
```

### REA Output Files:
```
rea-output/
├── onvue_analysis.json      # OnVUE binary analysis
├── pmi_analysis.json        # PMI binary analysis
├── comparison.json          # Shared core detection
└── evidence/
    ├── process_scan.png     # Process scan detection
    ├── display_detection.png # Display detection
    └── capture_path.png     # Screen capture path
```

## 5. Risk Mitigation

| Risk | Mitigation | Status |
|------|------------|--------|
| OnVUE update detection | Dynamic obfuscation + runtime hooks | ✅ Implemented |
| PMI behavioral analysis | Smooth cursor + random delay | ✅ Implemented |
| Display config changes | Display stabilization module | ✅ Implemented |
| Capture path detection | WDA_EXCLUDEFROMCAPTURE + DXGI hook | ✅ Implemented |
| Process name detection | Process obfuscation + EnumProcesses filter | ✅ Implemented |
| Input pattern detection | Random delay + smooth cursor | ✅ Implemented |
