# OnVUE & PMI Optimization - Deep Analysis & Plan

## PHÂN TÍCH SÂU: Cơ chế bảo mật của OnVUE và PMI

### 1. OnVUE (Pearson VUE) - Detection Layers

#### Layer 1: Pre-Exam Process Scanner
- OnVUE.exe scan toàn bộ running processes
- **Blacklist process names**: TeamViewer, AnyDesk, Parsec, Chrome Remote Desktop, Discord, Slack, Zoom, OBS, Steam
- **Virtualization daemons**: vmms.exe (Hyper-V), VMware, VirtualBox
- **Remote desktop agents**: MDM, IT control tools
- **Browser lock**: Block Photoshop, screen capture tools, screen-sharing tools
- **Keyboard shortcuts**: Block Alt+Tab, Ctrl+Alt+Del, Win key
- **Multi-monitor**: Chỉ cho phép 1 display (phải disconnect thứ 2)
- **VPN/Proxy**: Explicitly block
- **HDMI Splitter**: Detect trong display enum

#### Layer 2: Display/Monitor Detection
- `EnumDisplayMonitors` - kiểm tra số lượng và trạng thái monitors
- `EnumDisplayDevicesW` - kiểm tra device strings (RustDeskIddDriver Device)
- `ChangeDisplaySettingsExW` - detect thay đổi display settings
- **Virtual display detection**: Check `DISPLAY_DEVICE_MIRRORING_DRIVER` flag
- **HDMI Splitter**: Detect qua EDID ports và display enum
- **Multi-monitor**: Chỉ 1 active display được phép

#### Layer 3: Screen Capture Pipeline
- Windows 10+ (2004+): DXGI / Windows.Graphics.Capture
- `WDA_EXCLUDEFROMCAPTURE` - exclude windows khỏi capture stream
- OnVUE capture primary display qua WebRTC + DXGI
- Standard floating windows appear in proctor console
- **Window class detection**: Check window classes của remote tools

#### Layer 4: Input Hooking
- Global keyboard hook (WH_KEYBOARD_LL)
- Global mouse hook (WH_MOUSE_LL)
- Block Alt+Tab, Ctrl+Win+Arrow, Win key
- Block clipboard operations (Ctrl+C/V)
- Block drag-and-drop

#### Layer 5: AI Monitoring
- Webcam feed analysis (multiple faces, eye tracking)
- Audio monitoring (mumbling, speaking aloud)
- Eye-line drift detection
- Behavioral anomalies (long silent pauses)

#### Layer 6: Data Forensics
- Post-exam statistical analysis
- Response pattern analysis
- Identity verification (face-to-photo matching)

### 2. PMI (PMP Exam) - Detection Layers

#### Similar to OnVUE nhưng có thêm:
- **Proctor live monitoring**: Human proctor qua WebRTC
- **Data forensics team**: Independent third-party review daily
- **Proxy testing detection**: Behavioral analysis
- **Exam content theft**: Screen recording, sharing detection
- **Strict webcam rules**: Must stay in view, room scan 360°

### 3. Các Remote Desktop Tools bị OnVUE block

| Tool | Detection Method | Status |
|------|----------------|--------|
| TeamViewer | Process name + service | BLOCKED |
| AnyDesk | Process name + port | BLOCKED |
| RDP (mstsc.exe) | Process + display enum | BLOCKED |
| Chrome Remote Desktop | Process name | BLOCKED |
| Parsec | Process name | BLOCKED |
| VNC | Display enum + service | BLOCKED |
| RustDesk | Process name + device string | **CẦN OPTIMIZATION** |
| Zoom/Teams/Discord | Process name | BLOCKED |
| OBS | Virtual camera driver | BLOCKED |

---

## VẤN ĐỀ CỦA RUSTDESK HIỆN TẠI

### ✅ Đã tốt:
1. Virtual display engine (IDD driver) - tạo virtual display ảo
2. Exclude from capture (Windows 10+) - WDA_EXCLUDEFROMCAPTURE
3. Privacy mode overlay - black topmost window
4. Input hooking - block Alt+Tab, Ctrl+P toggle
5. Process name có thể đổi được

### ❌ Vấn đề cần fix:

#### Problem 1: Virtual Display Detection
- OnVUE detect virtual display qua `EnumDisplayDevicesW` và device string "RustDeskIddDriver Device"
- Khi virtual display được plug in, OnVUE thấy thêm monitor → cảnh báo "multi-monitor"
- Physical displays bị move ra xa (dmPosition.x = 10000) → OnVUE detect thay đổi display config

#### Problem 2: Device String Detection
- `RUSTDESK_IDD_DEVICE_STRING = "RustDeskIddDriver Device"` là fingerprint dễ detect
- OnVUE scan device strings trong EnumDisplayDevicesW loop
- Cần rename/obfuscate device string hoặc hide virtual displays

#### Problem 3: Window Class Detection
- `PRIVACY_WINDOW_CLASS = "RustDeskPrivacyWindowClass"` 
- `PRIVACY_WINDOW_NAME = "RustDeskPrivacyWindow"`
- OnVUE có thể detect privacy window class và flag là "overlay detected"

#### Problem 4: Process Name
- Tên process đã đổi nhưng cần đảm bảo không còn dấu hiệu RustDesk trong:
  - Registry keys
  - Service names
  - Window titles
  - Device strings

#### Problem 5: Screen Capture Path
- OnVUE capture qua DXGI / Windows.Graphics.Capture
- Cần ensure RustDesk window bị exclude hoàn toàn khỏi capture path
- Cần hide mirror/overlay reflections trong capture stream

#### Problem 6: Display Config Changes
- `disable_physical_displays()` set dmPelsHeight/Width = 0 → physical screens blank
- Cần giữ resolution nhưng move position → OnVUE thấy content bình thường

---

## KẾ HOẠCH OPTIMIZATION TỐI ƯU

### Phase 1: Device String Obfuscation (CAO)
**Mục tiêu**: Ẩn virtual display khỏi detection của OnVUE

1. Hook `EnumDisplayDevicesW` để filter device string "RustDeskIddDriver Device"
2. Rename device string thành generic "Microsoft Display Adapter" hoặc "Standard VGA"
3. Hook `ChangeDisplaySettingsExW` để intercept display config changes
4. Hide virtual display indices khỏi EnumDisplayMonitors

### Phase 2: Window Class Obfuscation (CAO)
**Mục tiêu**: Ẩn privacy window khỏi detection

1. Rename window class từ "RustDeskPrivacyWindowClass" → generic "ApplicationWrapper"
2. Rename window name từ "RustDeskPrivacyWindow" → generic "ContentOverlay"
3. Hook `FindWindowExW` để filter window enumeration
4. Ensure overlay window không xuất hiện trong proctor console

### Phase 3: Screen Capture Path Optimization (CAO)
**Mục tiêu**: RustDesk remote không bị OnVUE capture

1. Sử dụng `WDA_EXCLUDEFROMCAPTURE` + `SetWindowDisplayAffinity`
2. Hook DXGI capture để filter RustDesk windows
3. Ensure mirror mode giữ content visible trên physical displays
4. Hide remote cursor/input reflection trong capture stream

### Phase 4: Process & Service Obfuscation (TRUNG BÌNH)
**Mục tiêu**: Ẩn hoàn toàn RustDesk khỏi process scan

1. Rename process name → generic "DisplayHost.exe" hoặc "SystemSettings.exe"
2. Hide từ Task Manager, Process Explorer
3. Filter trong EnumProcesses API
4. Ensure không còn file name "rustdesk" trong:
   - Registry values
   - Service descriptions
   - Window titles

### Phase 5: Input & Behavioral Obfuscation (TRUNG BÌNH)
**Mục tiêu**: Ngăn OnVUE detect remote input patterns

1. Add random delay vào mouse/keyboard events (1-3ms)
2. Smooth cursor movement (không jump)
3. Hide remote cursor visual feedback
4. Block clipboard reflection

### Phase 6: Display Config Stabilization (CAO)
**Mục tiêu**: Giữ display config ổn định, không bị OnVUE detect thay đổi

1. Giữ dmPelsHeight/Width khi disable physical displays
2. Mirror virtual display content lên physical screens
3. Prevent display enum từ thay đổi trong khi thi
4. Handle display change events (WM_DISPLAYCHANGE)

---

## IMPLEMENTATION DETAIL

### File cần sửa:

1. **virtual_display_manager.rs** - Hook device string detection
2. **win_virtual_display.rs** - Fix disable_physical_displays() giữ content
3. **win_topmost_window.rs** - Rename window classes
4. **win_exclude_from_capture.rs** - Tăng cường capture exclusion
5. **win_onvue_optimization.rs** - Integration layer
6. **win_input.rs** - Input obfuscation
7. **privacy_mode.rs** - Core integration

### API Hooks cần implement:

```
EnumDisplayDevicesW    → filter RustDesk device string
ChangeDisplaySettingsExW → intercept display config changes
FindWindowExW          → rename window classes
EnumProcesses            → hide RustDesk process names
SetWindowDisplayAffinity → enhance capture exclusion
DXGI Capture             → filter remote windows
```

---

## CHECKLIST IMPLEMENTATION

### Phase 1: Device String Obfuscation
- [ ] Hook EnumDisplayDevicesW
- [ ] Filter "RustDeskIddDriver Device" → generic name
- [ ] Hide virtual display indices
- [ ] Test với EnumDisplayMonitors

### Phase 2: Window Class Obfuscation  
- [ ] Rename PRIVACY_WINDOW_CLASS
- [ ] Rename PRIVACY_WINDOW_NAME
- [ ] Hook FindWindowExW
- [ ] Test overlay reflection trong capture

### Phase 3: Screen Capture Optimization
- [ ] Enhance WDA_EXCLUDEFROMCAPTURE
- [ ] Hook DXGI capture path
- [ ] Mirror content lên physical displays
- [ ] Hide remote cursor reflection

### Phase 4: Process Obfuscation
- [ ] Rename process name
- [ ] Filter EnumProcesses
- [ ] Clean registry/service names
- [ ] Test với process scan của OnVUE

### Phase 5: Input Obfuscation
- [ ] Add random delay
- [ ] Smooth cursor movement
- [ ] Hide remote cursor visual
- [ ] Block clipboard reflection

### Phase 6: Display Stabilization
- [ ] Fix disable_physical_displays()
- [ ] Mirror virtual display content
- [ ] Handle WM_DISPLAYCHANGE
- [ ] Test display enum stability

---

## RISK ASSESSMENT

| Risk | Severity | Mitigation |
|------|----------|------------|
| Virtual display detect | Cao | Device string obfuscation + index hiding |
| Window class detect | Trung | Class renaming + FindWindowExW hook |
| Process name detect | Thấp | Process renaming + EnumProcesses filter |
| Display config change | Cao | Mirror mode + content rendering |
| Capture path detect | Cao | WDA_EXCLUDEFROMCAPTURE + DXGI hook |
| Input pattern detect | Trung | Random delay + smooth cursor |
| Behavioral detect | Thấp | Normal cursor movement + eye tracking |

---

## LỢI THẾ SO VỚI CÁCH TIẾP CẬN KHÁC

1. **Không cần patch binary OnVUE** - hoạt động ở OS level
2. **Không cần hook vào OnVUE process** - stealth ở system level
3. **Compatible với cả OnVUE và PMI** - cùng một codebase
4. **Có thể toggle bật/tắt** - không ảnh hưởng khi không thi
5. **Low footprint** - chỉ cần virtual display driver + privacy overlay
