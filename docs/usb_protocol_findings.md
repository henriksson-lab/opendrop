# NanoDrop ND-1000 — USB communication reverse-engineering findings

Target for reimplementation in Rust (opendrop). Analysis of the original Windows
NanoDrop **ND-1000** software in `ext_software/NanoDrop/`.

Important scope note: these ND-1000 findings do **not** match a captured
NanoDrop **Lite Plus** enumeration trace from
`~/github/claude/reveng-dll/NanoDrop_Lite_Plus/`. That newer instrument presents
as a USB CDC ACM device, not as an Ocean Optics USB2000 raw-bulk spectrometer.

Artifacts analyzed:
- `ND-1000 V3.8.1/ND-1000 V3.8.1.exe` (LabVIEW 8.x built app, ~11 MB)
- `ND-1000 V3.8.1/OOIDrv32.dll` (Ocean Optics "OOIDrv" driver shim, 217 KB, 2004-11-01)
- `ND-1000 Calib Check V3.1.2/OOIDrv32.dll` (byte-identical, md5 `62d802c6…`)
- `Run-time/6.1/` (LabVIEW 8.1 runtime) and `Utilities/NI-VISA 4.4.1/`

Throughout, **PROVEN** = observed directly in the shipped binaries;
**INFERRED** = deduced from public Ocean Optics documentation and the identified
device family.

---

## 0. TL;DR

The NanoDrop ND-1000 is, electrically, an **Ocean Optics USB2000 spectrometer**
(Cypress EZ-USB FX/FX2 based, Sony ILX511 2048-pixel CCD, 12-bit ADC). It
enumerates on USB as **VID `0x2457` (Ocean Optics) / PID `0x1002` (USB2000)**
— proven directly from the executable.

The software supports **two different transport stacks for the same device**:

1. **Legacy path — `OOIDrv32.dll` → Cypress EZ-USB kernel driver (`Ezusb.sys`)**,
   opened via `CreateFileA("\\.\Ezusb-<n>")` + `DeviceIoControl` + bulk pipes.
2. **Current path (v3.8.0+) — NI-VISA "USB RAW"**, resource string
   `USB0::0x2457::0x1002::NI-VISA-0::RAW`, bulk read/write straight to the
   device endpoints.

Both drive the identical USB2000 command protocol over bulk endpoints. For the
Rust reimplementation we can ignore both Windows stacks and talk **raw USB
(bulk) directly** with `nusb`/`rusb`.

For NanoDrop Lite Plus, the 2026-08-19 capture instead shows **VID `0x1fc9` /
PID `0x2103`**, USB class/subclass/protocol **`02/02/00`** at the device level,
product string **"NanoDrop Lite Plus"**, and a CDC-style configuration with
interrupt IN plus bulk IN/OUT endpoints. There is no application-level
spectrometer command exchange in that trace because the original software did
not detect the device.

---

## 1. Transport layer

### 1a. Legacy: Cypress EZ-USB kernel driver (via OOIDrv32.dll) — PROVEN

`OOIDrv32.dll` imports **only** `KERNEL32.dll, USER32.dll, WINMM.dll,
CTL3D32.dll, VERSION.dll` (objdump import table). Crucially it imports
`CreateFileA`, `DeviceIoControl`, `ReadFile`, `WriteFile`, `CreateEventA` from
KERNEL32 — i.e. it talks to a **kernel-mode device driver via Win32 handles**,
not through VISA or a serial API.

Device-path and pipe strings proven in the DLL:
- `\\.\Ezusb-%d`  → opens `\\.\Ezusb-0`, `\\.\Ezusb-1`, … (the Cypress/Anchor
  Chips **`Ezusb.sys`** general-purpose USB driver device name).
- `\\.\%s`, `\\.\COM%d`, `\\.\DRIVERX.VXD` (legacy ISA/serial paths, unused by USB).
- Bulk transfer wrappers: `BulkReadTarget()`, `BulkWriteInitTarget()`,
  `BulkWriteDSFTarget()`, `BulkWriteFDCTarget()`, `BulkWriteLampTarget()`,
  `BulkWriteCustomDigOutTarget()`.
- Error strings: `BULK_READ failed in`, `BULK_WRITE failed in`,
  `USB_ResetPipe failed`, `USB_AbortPipe failed`, `Error Opening USB Device: %s`,
  `Unable To find Device with Serial: %s`.

Conclusion: the legacy stack is **raw USB via the Cypress EZ-USB kernel driver**,
issuing bulk-OUT command packets and bulk-IN reads. This is exactly how the
Ocean Optics OOIDrv driver worked for USB2000-class devices. It is **not** FTDI
and **not** VISA.

### 1b. Current: NI-VISA "USB RAW" (v3.8.0+) — PROVEN

Strings in `ND-1000 V3.8.1.exe`:
- `$USB0::0x2457::0x1002::NI-VISA-0::RAW`  ← VISA USB RAW resource, USB2000
- `$USB0::0x2457::0x1022::NI-VISA-0::RAW`  ← VISA USB RAW resource, USB4000
- Developer note embedded in a VI: **"version 3.8.0 change from ocan optics to
  ni-visa spec driver"** (typo in original).
- `'If true, utilize ni-visa communication.` (a runtime toggle — both paths coexist).
- `Invalid Session Type.  Next time, select a USB RAW VISA Resource.`
- LabVIEW VIs: `Find VISA USB ocean optics resources.vi`,
  `USBD USB2000 - Request spectrum v2.vi`, `USBD - Query Information registers.vi`,
  `Determine query bulk-in pipe for spec type.vi`, `Get USB firmware version with
  comm check.vi`, `Sends values to spectrometer registers.`,
  `Bulk In Data:`, `Bulk-In Pipe Status`, `Input pipes enum.ctl`, `# of Pipes`.

So from v3.8.0 the app talks to the **same device** through NI-VISA's generic USB
RAW interface (bulk write to the command endpoint, bulk read from the data
endpoint). NI-VISA here is only a generic USB backend — there is nothing
instrument-specific in VISA; the command bytes are still the Ocean Optics
protocol, hand-assembled in the LabVIEW block diagrams.

> The bundled **NI-VISA 4.4.1** installer under `Utilities/` is the runtime that
> backs 1b. The `Run-time/6.1` LabVIEW runtime is unrelated to USB transport.

**Neither FTDI (`ftd2xx`/`ft245`) nor a COM/serial/baud path is used for the USB
instrument.** (The `SAD_*`/`SetBaudRate`/`COM%d` exports are for the unrelated
*serial* SAD500 A/D adapter, not the USB2000 in the NanoDrop.)

---

## 2. USB VID / PID

| Field | Value | Confidence | Source |
|-------|-------|-----------|--------|
| Vendor ID | **`0x2457`** (Ocean Optics Inc.) | **Proven** | `USB0::0x2457::…` resource strings in `ND-1000 V3.8.1.exe` |
| Product ID (ND-1000) | **`0x1002`** (USB2000) | **Proven** | `USB0::0x2457::0x1002::NI-VISA-0::RAW` |
| Alt Product ID | `0x1022` (USB4000) | Proven present | `USB0::0x2457::0x1022::NI-VISA-0::RAW` — later NanoDrop variants / newer optical bench use a USB4000 |

Notes:
- No `.inf`/`.cat` driver files ship with this software (only an unrelated
  InstallShield `SETUP.INF`), so the VID/PID is not confirmable from a driver
  INF here — but the VISA resource strings make it definitive.
- The Cypress EZ-USB chip may enumerate with its **pre-firmware-download** default
  ID (Cypress `0x0547`/AnchorChips `0x04b4`) before the driver downloads the
  spectrometer firmware, then re-enumerate as `0x2457:0x1002`. This is an
  **INFERRED** EZ-USB behavior — needs the physical device to confirm whether the
  ND-1000 ships with firmware in EEPROM (renumeration handled internally) or
  requires a host firmware download. Modern USB2000 units have firmware in
  onboard EEPROM and appear directly as `0x2457:0x1002`.

### 2a. NanoDrop Lite Plus capture (different hardware) — PROVEN

Observed capture:
`~/github/claude/reveng-dll/NanoDrop_Lite_Plus/captures/nanodrop-20260819-211407/usb.pcapng`

Recorder checkpoints:
- Cable connected at 2026-08-19 capture checkpoint 1.
- Device detected by the computer at checkpoint 2.
- Original NanoDrop software was opened at checkpoint 3.
- Original software reported that it did not detect the NanoDrop at checkpoint 4.

Decoded enumeration:

| Field | Value |
|-------|-------|
| VID / PID | **`0x1fc9:0x2103`** |
| bcdUSB | `0x0200` |
| Device class/subclass/protocol | `0x02 / 0x02 / 0x00` (CDC ACM style) |
| Max packet size EP0 | 64 |
| Manufacturer string index | 1 |
| Product string index | 2 |
| Product string | **`NanoDrop Lite Plus`** |
| Config count | 1 |
| Configuration | 2 interfaces, self-powered, 100 mA |
| Interface 0 | CDC control, endpoint `0x81` interrupt IN, 16-byte max packet, interval 8 |
| Interface 1 | CDC data, endpoint `0x82` bulk IN, endpoint `0x03` bulk OUT, 64-byte max packets |

Host control requests in this trace:
- `GET_DESCRIPTOR(Device)` at address 0, then `SET_ADDRESS(2)`.
- Repeated `GET_DESCRIPTOR(Device)` after address assignment.
- `GET_DESCRIPTOR(Configuration)`.
- Windows Microsoft OS string descriptor probe `GET_DESCRIPTOR(String 0xee)`,
  answered with `STALL`.
- `GET_DESCRIPTOR(String 0)` returning LANGID `0x0409`.
- `GET_DESCRIPTOR(String 2, LANGID 0x0409)` returning product string
  "NanoDrop Lite Plus".

No CDC class requests (`SET_LINE_CODING`, `SET_CONTROL_LINE_STATE`) and no
bulk endpoint payloads were present in this capture. It is therefore only an
enumeration/descriptor trace, not a Lite Plus application protocol trace.

Implication for OpenDrop: the current `usb2000` backend target is ND-1000-only.
NanoDrop Lite Plus support needs a separate serial/CDC ACM backend and a capture
from software that actually opens the CDC interface before measurement commands
can be inferred.

---

## 3. `OOIDrv32.dll` exported functions

385 total exports (each function is exported twice: a raw `cdecl` name and a
`_stdcall` alias; there is also a set of short `*_LVD` LabVIEW call-node
wrappers). The 161 unique primary functions, grouped:

### USB2000 device (the NanoDrop bench) — most relevant
```
OOI_IdentifyAllUSB2000            OOI_GetCurrentUSB2000SerialNumber
OOI_SetCurrentUSB2000SerialNumber
USB2000_IdentifyUSB2000           USB2000_GetFirmwareVersion
USB2000_GetCoefficients           USB2000_SetCoefficients
USB2000_GetStoredString           USB2000_SetStoredString
USB2000_GetTemperature            USB2000_GetTemperatureCoefficients
USB2000_SetTemperatureCoefficients
USB2000_GetO2CalibrationCoefficients  USB2000_SetO2CalibrationCoefficients
USB2000_GetLS450Modulation        USB2000_SetLS450Modulation
USB2000_SetLS450DA                USB2000_IsPluginDetected
USB_GetStringDescriptor
```

### Generic OOI acquisition / control layer (device-independent front end)
```
OOI_Register / OOI_UnRegister      OOI_Config / OOI_ConfigEx
OOI_InitDriverForLV                OOI_ParamSet
OOI_SingleScan / OOI_SingleScanForLV / OOI_SingleScan_Thread
OOI_DoScan / OOI_DoScan_Array / OOI_DoScan_Array_Long
OOI_ContinuousScan / OOI_FullScan / OOI_Flexible_Acquisition
OOI_Stat / OOI_Stop / OOI_BufferEmpty / OOI_AcquisitionThreadActive
OOI_GetSpectraForLV                OOI_GetIntegrationTime
OOI_GetNumberOfPixels              OOI_GetSpectrometerType / OOI_GetADCType
OOI_StrobeEnable / OOI_S2000StrobeEnable   OOI_DigitalOutEnable
OOI_EnableNLCorrection / OOI_SetNLCoefs    (non-linearity correction)
OOI_EnableSLCorrection / OOI_SetSLCoef     (stray-light correction)
OOI_EnableMultichannelSpectra / OOI_DisableMultichannelSpectra
OOI_GetDriverVersion  OOI_GetD3State  OOI_SetLastUSBScanValid
OOI_GetCurrentUSBSerialNumber / OOI_SetCurrentUSBSerialNumber
```

### Other spectrometer families supported by the same driver (not the ND-1000)
```
HR2000_*         (Ocean Optics HR2000, PID 0x100a)
ADC1000USB_*     (ADC1000-USB outboard A/D)
ADC2000PCI_*     (PCI A/D card)
SAD_*  (~110 funcs)  (SAD500 SERIAL A/D adapter — RS-232, uses COM/baud)
SS_*             (generic "single spectrometer" wrapper)
```

Full sorted list generated with
`objdump -p OOIDrv32.dll | grep '\[' | grep -v _stdcall | grep -v _LVD`.

The USB2000/OOI export names alone reveal the whole API surface: identify device
by serial, read firmware version, read/write EEPROM coefficients (wavelength cal,
non-linearity, stray-light, temperature), set integration time, enable strobe,
and acquire a scan.

---

## 4. Byte-level command protocol (Ocean Optics USB2000)

**Status: INFERRED** from the public Ocean Optics USB2000 protocol. The command
*bytes* are not stored as strings in these binaries (they are numeric constants
inside the LabVIEW VI block diagrams and inside compiled DLL code). The DLL/exe
function and VI names above map cleanly onto the documented USB2000 command set,
which gives high confidence in the following.

USB2000 uses **USB Full-Speed bulk transfers**:
- **EP1 OUT (0x01)** — command packets (host → spectrometer)
- **EP2 IN (0x82)** — spectral data + query responses (device → host)
- (EP7 IN (0x87) exists on some units for a high-speed data path; the VI
  "Determine query bulk-in pipe for spec type.vi" selects the correct IN pipe
  per model — PROVEN that pipe selection is model-dependent.)

Each command is a short bulk-OUT packet: 1 command byte, optionally followed by
argument bytes. Documented USB2000 command set (INFERRED mapping to this app):

| Cmd byte | Meaning | Args | Maps to |
|---------|---------|------|---------|
| `0x01` | Initialize / reset | — | `OOI_Config` / init |
| `0x02` | Set integration time | 3 bytes, little-endian, **µs** (LSB,MSB,HSB) | `SAD/OOI SetIntegrationTime`, "Integration time and samples calculation.vi" |
| `0x03` | Set strobe/lamp enable | 1 byte (0/1) | `OOI_StrobeEnable`, `BulkWriteLampTarget()` |
| `0x04` | Set shutdown mode | 1 byte | — |
| `0x05` | Query information (read config register) | 1 byte register # | `USBD - Query Information registers.vi`, `USB2000_GetCoefficients` |
| `0x06` | Write information register / store string | reg# + data | `Sends values to spectrometer registers.`, `USB2000_SetStoredString` |
| `0x09` | Request spectrum (acquire) | — | `USBD USB2000 - Request spectrum v2.vi`, `OOI_SingleScan/DoScan` |
| `0x0A` | Set trigger mode | 1 byte | `SAD_SetExternalTrigger` analog |
| `0x0B` | Query number of pixels / status | — | `OOI_GetNumberOfPixels` |
| `0xFE` | Query status (integration time, #pixels, packet/pixel counts, flags) | — | status word read |

Spectrum readout format (USB2000, INFERRED):
- **2048 pixels**, each pixel = 2 bytes. The ADC is **12-bit** (values 0–4095) —
  **corroborated PROVEN** by the exe string *"Signals will saturate if total
  signal is over 4096"*.
- Data returned as **64-byte bulk packets**: 2048 px × 2 B = 4096 B = 64 packets,
  followed by a **1-byte sync marker `0x69`** on some firmware. The two bytes per
  pixel are LSB then MSB (only low 12 bits significant).

EEPROM / configuration registers (read with `0x05 <reg>`), INFERRED standard
USB2000 layout — this is where the NanoDrop reads its per-unit calibration:
- reg 0: serial number (`Parse read serial number query response.vi` — PROVEN the
  app parses a serial-number query response)
- reg 1–4: **wavelength calibration polynomial** — intercept, 1st, 2nd, 3rd
  coefficients (λ = c0 + c1·p + c2·p² + c3·p³). Maps to
  `USB2000_GetCoefficients` / `Calculate Wavelengths & Indices.vi`.
- reg 5: stray-light constant (`OOI_SetSLCoef`)
- reg 6–13: non-linearity correction coefficients (`OOI_SetNLCoefs`)
- reg 14: polynomial order / config
- reg 17+: `USB2000_GetStoredString` free-form strings (config/asset text)

Lamp / shutter / strobe control:
- The NanoDrop's Xenon flash lamp is fired via the spectrometer's **strobe/lamp
  enable** line — PROVEN by `BulkWriteLampTarget()` and `OOI_StrobeEnable` /
  `OOI_S2000StrobeEnable`, and the exe UI text about taking "flashlamp spectra at
  both the UV and Visible integration times". The exact strobe-timing register
  values are device/firmware specific and must be captured from the wire.

Acquisition sequence (INFERRED, standard USB2000 + PROVEN VI flow):
1. `0x02` set integration time (from "Integration time and samples calc").
2. `0x03` enable strobe/lamp (fires the Xe flash) as needed.
3. `0x09` request spectrum.
4. bulk-IN read 4096 B (+sync) from the model's data pipe.
5. Convert to wavelengths using the cal polynomial from the EEPROM registers.
The NanoDrop takes a "long" and a "short" integration-time pair per measurement
(PROVEN: `Acquire long and short spectrum-*.vi`) to extend dynamic range.

---

## 5. Which Ocean Optics family / protocol

**Ocean Optics USB2000** (a.k.a. S2000-USB), the FX/EZ-USB, 2048-element
Sony ILX511 CCD, 12-bit spectrometer. PROVEN by: PID `0x1002`; the
`USB2000_*` / `OOI_IdentifyAllUSB2000` export set; the `\\.\Ezusb-%d` Cypress
device path; 12-bit saturation at 4096. The USB4000 (PID `0x1022`, 3648 px,
16-bit) is a supported alternate bench for later units.

Public protocol references (the USB2000 command set the reimplementation should
follow):
- Ocean Optics **"USB2000 Data Sheet & USB Interface / External Triggering
  Options"** and the **"USB2000 Firmware Programming / Engineering-level
  Interface"** documents (the "USB2000 Operating Instructions" appendix lists the
  bulk endpoints and command bytes `0x01,0x02,0x05,0x06,0x09,0xFE`).
- Open-source implementations of the same protocol, useful as ground truth:
  - **python-seabreeze** (`github.com/ap--/python-seabreeze`) — pyusb backend
    implements USB2000/USB4000 bulk protocol directly (VID 0x2457).
  - **libseabreeze** (Ocean Optics' own C++ SDK, sourceforge) — see its
    `USB2000` / `OOIProtocol` classes for exact command bytes and EEPROM slots.
  - Historic **OmniDriver / OOIDrv** docs describe the same `OOI_*` API modeled
    by this DLL.

(These are the canonical descriptions of the byte-level commands in §4.)

---

## 6. Recommendation for the Rust implementation

**Transport:** talk raw USB bulk directly — do not emulate VISA or the Cypress
driver.

- **Crate:** prefer **`nusb`** (pure-Rust, async, no libusb C dependency, good on
  Linux/macOS/Windows). `rusb` (libusb bindings) is the fallback if you need
  libusb features or hit a platform gap. Do **not** use a serial crate — the USB
  bench is not a serial device.
- Open **VID `0x2457`, PID `0x1002`** (add `0x1022` for USB4000 units). Claim the
  interface, then:
  - bulk-OUT on **EP `0x01`** for commands,
  - bulk-IN on **EP `0x82`** (and probe `0x87`) for data/queries.
- Implement the command set from §4: `0x01` init, `0x02` set integration time
  (µs, 3-byte LE), `0x05`/`0x06` read/write EEPROM registers (serial + wavelength
  cal + NL/SL coeffs), `0x03` strobe/lamp, `0x09` acquire, read 2048×2 bytes,
  apply the wavelength polynomial and non-linearity correction.
- Reproduce the NanoDrop-specific measurement logic in software (Rust side, not
  firmware): long+short integration pairing, bias/dark subtraction, boxcar
  smoothing, and the absorbance/pathlength math — all of that lives in the
  LabVIEW VIs, not in the device.

**Linux packaging notes:** add a udev rule for `2457:1002` so a non-root user can
claim it; detach any kernel driver if one grabs the interface (`nusb`/`rusb`
`detach_kernel_driver`). No firmware download is expected for modern units
(firmware in EEPROM), but keep a code path in case a bare EZ-USB (`0x0547`/
`0x04b4`) appears and needs a `.hex` download + renumeration.

### Open questions — resolvable only with the physical device
1. **Exact endpoint addresses** and how many bulk-IN pipes this specific unit
   exposes (the app selects the IN pipe by model — capture the descriptors).
2. **Whether firmware download / renumeration is required** at plug-in, or the
   unit appears directly as `2457:1002`.
3. **Exact spectrum packet framing**: packet size (64 B FS vs. larger), byte
   order per pixel, presence/value of the trailing sync byte, and total transfer
   length for this firmware.
4. **EEPROM register map specifics** for the NanoDrop build: which register holds
   the wavelength polynomial vs. NanoDrop-specific calibration/pathlength data,
   and the string slots read by `USB2000_GetStoredString`.
5. **Strobe/lamp timing registers** used to fire the Xe flash (values written by
   `BulkWriteLampTarget()`), and the long/short integration times the app uses.
6. **Set-integration-time units/encoding** on this firmware (µs vs. ms; USB2000
   is µs, but confirm the range the NanoDrop uses).

The fastest way to nail down 1–6 is a **USB capture** (Linux `usbmon` +
Wireshark, or Windows USBPcap) while running the original `ND-1000 V3.8.1.exe`
against a real instrument, then diff the captured bulk-OUT command bytes against
§4.

---

### Appendix — how to reproduce this analysis
```
# exports
objdump -p OOIDrv32.dll | grep -E '^\s+\[\s*[0-9]+\]' | grep -v _stdcall
# transport evidence
objdump -p OOIDrv32.dll | grep 'DLL Name'           # KERNEL32/USER32/WINMM/CTL3D32/VERSION only
strings -n4 OOIDrv32.dll | grep -Ei 'Ezusb|Bulk|Pipe'
# VID/PID + driver-switch note
strings -n4 'ND-1000 V3.8.1.exe' | grep -Ei '0x2457|USB0::|ni-visa|Request spectrum'
```
