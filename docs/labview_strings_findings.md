# NanoDrop ND-1000 — LabVIEW EXE String Extraction Findings

Reverse-engineering notes to support a Rust + Slint re-implementation of the
NanoDrop ND-1000 desktop application. All strings below were extracted with
`strings` / `grep` from the shipped Windows executables. No source is available;
these are the human-readable literals embedded in the LabVIEW-built EXEs (VI
names, control/indicator captions, tip-strips, dialog text).

## Source files analyzed

| File | Type | Notes |
|------|------|-------|
| `ND-1000 V3.8.1/ND-1000 V3.8.1.exe` | PE32 GUI, ~11 MB, LabVIEW 8.x built app | Main application. ~190k ASCII strings, very few UTF-16. |
| `ND-1000 Calib Check V3.1.2/ND-1000 Calibration Check 3.1.2.exe` | PE32 GUI, ~1.7 MB | Standalone calibration-check utility. |
| `ND-1000 V3.8.1/Configuration.ini` | text | `UsersManualFileName=ND-1000-v3.8-Users-Manual.pdf`, `ReadOnly=True` |
| `ND-1000 V3.8.1/ND-1000 V3.8.1.ini` | text | LabVIEW app-config: `appFont "MS Sans Serif" 18`, `SilentDatalogConvert=True` |
| `ND-1000 Calib Check .../...3.1.2.ini` | text | `useTaskBar = False` |
| `Run-time/6.1/errors/English/*.txt` | XML | Bundled NI LabVIEW 6.1 run-time error tables (generic, not app-specific). |

Extraction was ASCII-dominant. `strings -n 5 -e l` (UTF-16LE) produced almost
nothing, so all useful literals came from `strings -n 6` (8-bit).

Copyright lines found: `Copyright 2007-2010 Thermo Fisher Scientific, Inc.`
(main app) / `Copyright 2007-2008 ...` — so ND-1000 by this era is a Thermo
Fisher product line (originally NanoDrop Technologies). Support contact embedded:
`302-479-7707, nanodrop@thermofisher.com`.

---

## 1. Measurement modules (the "Main Menu" apps)

The app is organized as a **Main Menu** that launches "major modules". Each has a
VI and a descriptive tip-string (quoted verbatim):

| Module (VI) | Description string embedded in EXE |
|-------------|-------------------------------------|
| **Nucleic Acid** (`Nucleic Acids Measurment w-SG.vi`) | "Accesses Spectral Profile and Quantitation of Nucleic Acids (2-3700 ng/ul dsDNA). Use for Nucleic Acid measurement" / "Major module for measuring nucleic acids." |
| **UV-Vis** (`UV-Vis.vi`) | "Accesses 220 - 750nm Spectral Scan. Use for general UV/Vis measurements" / "Major module for measuring UV-Vis spectra." |
| **Protein A280** | "Major module for measuring Protein A280. ... based on the Nucleic Acid Module, which is very similar." / "Accesses Spectral Profile and Quantitation of Purified Protein (0.1 mg/ml to 100 mg/ml purified BSA)." |
| **Cell Cultures** (`Cell Cultures.vi`, "Cell Cultures Module") | "Accesses 600nm Absorbance and Spectral Profile of cell suspensions. Cell culture density measurement" / "Major module for measuring Cell Cultures spectra." |
| **MicroArray** (`MicroArray Measurement ver301.vi`) | "Major nano drop module for microarray measurments." / "Accesses Spectral Profile and Quantitation of Fluorescent-dye incorporation (0.2 - 100 pmol/ul)" |
| **Proteins & Labels** | "Major nano drop module for protein and labels measurments." (measures native + labeled proteins; "Measure Native & Labeled Proteins") |
| **Protein methods** (Bradford / BCA / Pierce / Lowry) | "Major nano drop module for protein and photo methods measurments. ... Required input 'Method' determines the particular protein or photo method to use." |
| **Diagnostics** | "This major module is a pop-up GUI that allows the user to perform an intensity check and perform other diagnostics." / "Accesses Spectrophotometer Diagnostics screen" |
| **Calibration Check** | "Accesses Spectrophotometer Diagnostics and Calibration Check modules." |
| **Dye Editor** (`Edit dye parameters.vi`) | "Accesses the Dye Editor software to edit and/or add dyes to the table ... Pre-defined methods are indicated by a diamond and cannot be deleted or modified." |

### Protein "method" sub-types (colorimetric assays)
Selected by the "Protein methods" module; ranges quoted verbatim:

- **Bradford** — Protein-dye complex, **0.010 – 8 mg/ml** ("Bradford Protein measurement", `Protein - Bradford Measurement.vi`)
- **BCA** — Protein-Cu complex, **0.010 – 10 mg/ml** ("BCA Protein measurements")
- **Lowry** — Protein-Cu-Molybdate complex, **0.100 – 4 mg/ml**
- **Pierce 660nm** — Protein-Pierce 660nm, "Use the Pierce 660nm reagent to perform a BLANK measurement." ("Protein Pierce 660nm measurement")
- Test-type discriminator VI: `Check if test type is BCA-Bradford-Lowry.vi`

---

## 2. Sample types and constant factors

### Nucleic-acid sample-type enum
Control `DNA type with ssDNA enum-dialog.ctl` / `DNA type without ssDNA enum.ctl`,
caption **"Sample Type"**. Enum members (these are the classic A260→conc factors,
in ng/µl per 1.0 A260 unit at 10 mm-equivalent):

| Enum member | Meaning | Factor (ng/µl per A260) |
|-------------|---------|--------------------------|
| **DNA-50** | dsDNA | 50 |
| **RNA-40** | RNA | 40 |
| **ssDNA-33** | single-stranded DNA | 33 |

(Also references "added ssDNA" — the ssDNA member was added in a later version, hence the two enum variants.) There is an "Other" path where the user supplies a custom factor. Output column literal for the applied factor is **"Constant"**.

### Protein A280 sample-type enum
Control `A280 sample types enum.ctl`; concentration method set via
`Sets protein concentration analysis method`. Members and their embedded
E1% (extinction coefficient of a 1% / 10 mg/ml solution, units L/g·cm):

| A280 sample type | E1% (L/g·cm) |
|------------------|--------------|
| **1 Abs = 1 mg/mL** (generic, default) | factor 1.0 |
| **BSA (E1%)** | **6.67** |
| **IgG (E1%)** | **13.6** |
| **Lysozyme (E1%)** | **26.4** |
| **Other protein (E 1%)** | user-supplied E1% |
| **Other protein (E & MW)** | user-supplied molar extinction ε (1/(M·cm)) + MW (kDa) |

Supporting VI/labels:
- `Calculate E1% from eps and MW.vi` — E1% = ε / (10 · MW).
- Field captions: "Ext. Coeff. E1%", "Extinction coeff. of protein", "Mol. Wt. kDa", "Epsilon", "Absorbance coefficient in units of 1/(M-cm)".
- Tip: "This factor is used to multiply the A280nm value to obtain the respective protein concentration (mg/ml)."
- User-factor calibration formula embedded: "set the A280 Factor control to 1 Abs = 1 mg/mL and measure a known sample ... User Factor = B/A" where A = measured conc @ 1 Abs=1mg/mL, B = known conc.

### MicroArray / Proteins & Labels — dye model
- Two dyes per sample: fields "Dye 1 name / Dye 1 nm / Dye 1 abs. / Dye1 uM", same for Dye 2.
- "Normalized Absorbance at Dye 1/2 maximum (1mm)" and "(10mm)".
- Output units: **pmol/ul** (fluorescent-dye incorporation, 0.2–100 pmol/ul).
- `Normalization mode enum - Parray.ctl`, `Dye cluster v3-1.ctl`.

---

## 3. Spectrometer / optical parameters

- **Wavelength range: 220 – 750 nm.** The data-log column headers enumerate the
  spectral axis explicitly at **1.0 nm steps**: `220.0 221.0 222.0 … 749.0 750.0`
  (i.e. 531 points across 220–750 nm as stored/reported).
- Underlying detector: **Ocean Optics USB2000** spectrometer. Labels: "# pixels USB2000",
  "USB2000 serial number. Same as label on unit." Driver DLL present: `OOIDrv32.dll`.
  (Calib-check era also references S1000/S2000 trigger modes.)
- Multi-channel architecture: **Master + up to 7 Slave channels** ("Master channel",
  "Slave 1..7 channel wavelength array", "Enables Slave N spectrometer channel. S2000 only").
- Per-channel wavelength calibration is a polynomial: "First/Second wavelength
  coefficient for the Master channel", "Wavelength intercept for the Master channel",
  "Forward Coefficients", "Reverse Coefficients", "Polynomial Fit Coefficients".
- **Non-linearity correction**: "NL correction factors", control tip: "Optional
  Non-Linearity correction order. If correction is required, make sure this value
  is not 0, the corresponding coefficients are present and activated..."
- **Pathlength**: dual-pathlength design — captions "1 mm Path", "0.2 mm Path",
  "10 mm Absorbance", "1 mm Absorbance"; results reported normalized to 10 mm
  equivalent. Config tip: "The first 7 digits are the pathlength calibration
  coefficients. If these are zeros, no calibration coefficients have been loaded
  into the spectrometer and the default value of 1.000 is used for both the long
  and short path coefficients." Field names: "Long Corr. Factor", "Short Corr. Factor".
- **Integration / signal**: UV and Visible integration times; boxcar smoothing
  ("Software boxcar L & S with sat check.vi"); saturation limit **4096** counts
  ("Signals will saturate if total signal is over 4096"); "Correct for Electrical
  Dark Signal"; "Ignore insufficient light warning".
- **Blank/spectrum math**: "Blank applied to displayed spectrum", 340 nm
  normalization ("340 nm normalization"), baseline indices at "220 nm Index",
  "350 nm index", "400 nm Index"; A260/A280 percent-correction ("260 nm % correction",
  "280 nm % correction").

### Calibration-check reference lines (from Calib Check EXE)
Mercury/argon emission-line positions used for wavelength calibration:
- **253.6 nm** ("Measured position of the mercury 253.6 nm line")
- **404.7 nm** ("Measured position of the mercury 404.7 nm line")
- **546.1 nm** ("Position of the Hg 546.1 nm line")
- Also references **CG-3 / "CG33"** glass absorbance standard, "Target Abs. @ 350 nm, 1.0 mm path".
- Pass/fail language: "Within calibration specifications." vs "Conditional Pass:
  Refer to Calibration Check Tolerances ... if recalibration is desired." ; "Accuracy Error".

---

## 4. File formats and data logging

- Default archive location: **`C:\NanoDrop Data`** ("Note - all data is archived in
  'C:\NanoDrop Data'"). Data are auto-archived per measurement.
- **File extensions** (NanoDrop-specific, counts from strings):
  - `.ndf` — most common; data / method files (e.g. `Nucleic Acid ... v3.2.ndj` naming, `PicoGreen - dsDNA ... v2.5.nfd`).
  - `.ndj` — nucleic-acid archive/data-log files (dated: `Nucleic Acid 2005 09 09 v3.2.ndj`).
  - `.ndv`, `.ndt` — data files (`Filter file names for ndj and ndv.vi`, `Parse ndt file row for test type.vi`, "Return data start column index for ndt").
  - `.nfd` — method/standards files (dye methods, e.g. PicoGreen).
  - `.std` — saved standard curves ("You can only save VALID standard curves").
  - `.pdf` — user manual.
- There is an **Archive File Converter / Auto-Converter** ("convert to the current
  (3.2) version of ND-1000 files"); `.ini` flag `SilentDatalogConvert=True`.
- **Data-log row column header (tab-separated), verbatim — the canonical export format:**
  ```
  Sample ID	User ID	Date	Time	ng/ul	A260	A280	260/280	260/230	Constant	Cursor Pos.	Cursor abs.	340 raw	Measurement Type	Serial #	Config.	220.0	221.0	…	750.0
  ```
  i.e. metadata columns followed by the full 220–750 nm absorbance spectrum, one
  column per nm.
- **Standard-curve record**, verbatim:
  ```
  Std Curve	Ref conc	Ref abs	Std 1 conc	Std 1 abs	Std 2 conc	Std 2 abs	…	Std 7 conc	Std 7 abs	Std Curve
  ```
  (Reference blank + up to 7 standards.)
- MicroArray/dye log row: "Dye 1 name  Dye 1 nm  Dye 1 abs.  Dye2 uM ...".
- Report system: reports hold up to **12 samples** then auto-print/reset
  ("When 12 samples have been run, the report will automatically print and reset").
  Export options: "1 - Save complete report (so it can be reloaded later)",
  "2 - Export report as formatted", "3 - Export report and standards as formatted".

---

## 5. GUI text (buttons, tabs, dialogs, prompts)

### Buttons / controls
`Blank`, `Re-Blank` (`Re-Blank button strict type def.ctl`), `Measure`
(`Measure button strict type def v3.ctl`), `Show/hide` spectrum, `Print`,
`Export Report`, `Recall`, `Move Down` / "Sample arm ... down position",
"Print current screen to selected printer", "Click this button to return to the
Main Menu.", "Closes this module and returns to the main menu."

### Measurement workflow strings
- "Show/hide … Measure up to 5 replicates of the reference. Use 2 ul samples.
  The user may run a new 'Blank' at anytime if needed."
- Progress prompts: "Making BLANK measurement. Please wait...",
  "Making RE-BLANK measurement. Please wait...", "Making measurement. Please wait...",
  "Checking intensity. Please wait...", "Printing report. Please wait....".
- Result readout: "The … concentration is calculated and displayed in the indicator
  at the lower right."; "The display of the absorbance spectrum of the sample. The
  black cursor can be used to determine the absorbance at any wavelength ..."

### Sample-arm / physical-column troubleshooting (state-machine relevant)
- "* Sample arm - make sure sample arm is in down position"
- "* Sample surface is dirty - make sure surfaces are clean"
- "2. The liquid column is not forming (can be confirmed visually). If this is
  occurring, try cleaning both measurement pedestals (refer to cleaning procedure
  by clicking on button below). If column breakage persists, use a larger sample
  size (1.5 - 2 ul)." ("Check column break?")
- "If Retry fails, disconnect the USB cable and then reconnect and select 'Retry' again."
- "Attempting to reconnect. This could take a minute...."

### Units / axis labels seen in UI
`ng/ul`, `mg/ml`, `pmol/ul`, `A260`, `A280`, `260/280`, `260/230`, `Abs ratio`,
`1 mm Absorbance`, `10 mm Absorbance`, `%s Absorbance`, `Cursor nm`, `Cursor 1 Abs.`,
`Protein concentration (mg/ml)`, `Std. (mg/ml)`, `% std. dev. of samples measured`,
`% Error / Std. Dev.`.

---

## 6. Users, security, and preferences (state machine)

- Multi-user system with **security levels (level 10 = supervisor)**. "You cannot
  delete the last level 10 user!", "This is a pop-up panel which lets a system
  supervisor (security level of 10 required)... setup, edit and monitor user access".
- Password rules: "Invalid password. %d attempts left.", "Invalid password. Max
  attempts exceeded!", "Failed login attempt. User Id:", "The passwords do not
  match. Please re-enter.", "Minimum number of characters in a valid password."
- Idle handling: "Auto Shutdown in", "Reset idle timeout".
- Per-user default screen settings & preferences ("Accesses selected User's default
  screen settings.", "Current user preferences not found. Using defaults.").

---

## 7. Error / status messages (hardware + app state)

App-specific (main EXE):
- `"%s" not found.` (file open)
- "An error occured:" / "An error occurred attempting to convert file %s. Error: %s"
- "An error occurred attempting to evaluate the concentration."
- "There was an error loading the report format." / "...saving the standard curve."
  / "...loading the standard curve."
- "There is no report data to print. Printout cancelled."
- "Warning. No samples found in the report."
- "You can only save VALID standard curves. Collect more data points first."
- "Do you want to save the standard measurements before exit?"
- "Ignore insufficient light warning", "Cal warning / Calibrate", "1mm warning",
  "Accuracy Error", "Connection Error", "Active Errors".

Generic NI run-time error tables shipped alongside (`Run-time/6.1/errors/English/`,
LabVIEW 6.1 era — note the mismatch with the LabVIEW 8.x main app; these are legacy
bundle files): HiQ errors (-40000..-40014), Measure errors (-2001..-2101),
NI-Reports errors (-41000..-41005, 41000). Not app-specific but present at runtime.

---

## 8. Version / build info

- App title/version: **ND-1000 V3.8.1** (window/ini `[ND-1000 V3.8.1]`).
  Internal current data-file version referenced as **3.2**.
- `ND-1000 software version enum.ctl`, VIs: `Determine ND-1000 software version.vi`,
  `Make software version & serial # string.vi`, "Software version and instrument
  serial number".
- Firmware: "Get USB firmware version with comm check.vi".
- Calib-check app: "ND-1000 Calibration Check Version 3.1" / "NanoDrop Calibration
  Check Utility"; build tag `$Id: //labview/dev/plat/win/appsrc/exemain.c#2 $`.
- Bundled DLLs: `OOIDrv32.dll` (Ocean Optics USB spectrometer driver),
  `lvanlys.dll` (LabVIEW analysis), plus LabVIEW run-time (`lvrt.dll`, `mesa.dll`,
  `lvjpeg.dll`, `lvpng.dll`).

---

## Replication cheat-sheet (most load-bearing constants)

- **Spectral axis:** 220–750 nm, 1.0 nm spacing (stored/exported per-nm).
- **Nucleic-acid factors (ng/µl per A260):** dsDNA = 50, RNA = 40, ssDNA = 33; plus custom.
- **Protein A280 E1% (L/g·cm):** default 1 Abs = 1 mg/mL; BSA 6.67; IgG 13.6; Lysozyme 26.4; Other-E1%; Other (ε + MW, E1% = ε/(10·MW)).
- **Colorimetric ranges:** Bradford 0.010–8 mg/ml; BCA 0.010–10 mg/ml; Lowry 0.100–4 mg/ml; Pierce 660nm.
- **Cell culture:** 600 nm OD. **MicroArray:** dye pmol/ul, 340 nm normalization.
- **Pathlengths:** 1 mm and 0.2 mm physical, normalized to 10 mm; 7-coeff pathlength cal, default 1.000.
- **Detector:** Ocean Optics USB2000; saturation 4096 counts; UV+Vis integration times; boxcar smoothing; NL polynomial correction.
- **Wavelength cal:** Hg lines 253.6 / 404.7 / 546.1 nm; per-channel forward/reverse polynomial coefficients.
- **Report batch size:** 12 samples → auto-print/reset. **Standards:** ref + up to 7.
- **Archive:** `C:\NanoDrop Data`, files `.ndf/.ndj/.ndv/.ndt/.nfd/.std`; TSV export with metadata + full spectrum columns.
