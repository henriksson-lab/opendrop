# NanoDrop ND-1000 (v3.x) Software GUI — Research for Open-Source Replica

**Purpose:** Reference document for building an open-source Rust + Slint replacement of the
original Thermo Scientific / NanoDrop Technologies **ND-1000 Spectrophotometer** operating
software (a LabVIEW-based Windows application). This describes the original UI, workflow,
screens, calculations, and layout so they can be replicated.

**Primary source:** *NanoDrop 1000 Spectrophotometer V3.8 User's Manual* (Thermo Fisher, rev.
12/10) — the local PDF `nd-1000-v3.8-users-manual.pdf` in `ext_software/NanoDrop/ND-1000 V3.8.1/`.
This manual contains embedded screenshots of every screen described below. Supplemented by the
local *Software Release Version Notes* PDF and web sources (listed at the end).

**Software identity / environment (from local files):**
- App title bar reads: **"NanoDrop 1000 3.x"** (e.g. `NanoDrop 1000 3.7`, `3.8`).
- Built in **LabVIEW**; ships as a single installer `ND-1000 V3.8.1.exe` (~11 MB) plus
  `OOIDrv32.dll` (Ocean Optics USB2000 spectrometer driver — the instrument uses an OO USB2000
  CCD spectrometer internally).
- **Fonts:** `MS Sans Serif` (the `.ini` sets `appFont/dialogFont/systemFont = "MS Sans Serif" 18`;
  the manual recommends **MS Sans Serif 8 pt** for the display — "Choosing an alternative font may
  result in some text being truncated"). This is the classic Windows 2000/XP grey look.
- **Minimum screen resolution: 1024×768** (Error 9003 fires below this). Windows start bar must be
  at the bottom, not the side. Target OS: Windows 2000 / XP / Vista(32) / Win7(32+64).
- Classic Win32 grey 3-D beveled buttons, grey window background, thin title bar with min/max/close.

---

## 1. Main Module / Menu Structure

### 1.1 The Main Menu screen
On launch (`Start → Programs → NanoDrop → ND-1000`), with the sampling arm down, the software opens
to a small **Main Menu** window. It is NOT a measurement screen — it is a launcher. (Note: in older
versions <2.5 the software opened directly into the Nucleic Acids screen; v3.x introduced this Main
Menu as the opening screen.)

The Main Menu has a Windows menu bar (**File | Help**), a **User** dropdown (account selector,
default = "Default"), and a grid of ~3 columns of large square buttons:

- **Column 1 (application modules):** Nucleic Acid, MicroArray, UV-Vis, Cell Cultures, Data Viewer
- **Column 2 (application modules):** Protein A280, Proteins & Labels, Protein BCA, Protein Bradford,
  Protein Lowry, Protein Pierce 660nm
- **Column 3 (utilities):** User's Manual, User Preferences, Utilities & Diagnostics,
  Dye/Chromophore Editor, Account Management, Change Password
- **Bottom:** a wide **EXIT** button.

(See ASCII sketch in §7.1.)

### 1.2 The application modules (enumerated)
The v3.8 software ships these **application (measurement) modules**:

| Module | What it measures | Concentration units | Requires standard curve? |
|---|---|---|---|
| **Nucleic Acid** | Concentration & purity of DNA/RNA | ng/µL | No (direct Beer-Lambert) |
| **MicroArray** | Nucleic acid conc. + fluorescent dye incorporation density | ng/µL (NA) + pmol/µL (dye) | No |
| **UV-Vis** | General UV-Vis spectrophotometry (any peak) | Absorbance only | No |
| **Cell Cultures** | "Absorbance" (light scattering) of suspended microbial cells (OD600) | Absorbance @ 600 nm | No |
| **Protein A280** | Concentration & purity of purified protein | mg/mL | No (uses extinction coeff.) |
| **Proteins & Labels** | Dye-labeled proteins, conjugates, metalloproteins | mg/mL + µM (dye) | No |
| **Protein BCA** | Protein conc. via BCA (bicinchoninic acid) assay, A562 | mg/mL | **Yes** (standard curve) |
| **Protein Bradford** | Protein conc. via Bradford assay, A595 | µg/mL | **Yes** |
| **Protein Lowry** | Protein conc. via Modified Lowry assay, A650 | mg/mL | **Yes** |
| **Protein Pierce 660nm** | Protein conc. via Pierce 660 nm assay, A660 | µg/mL | **Yes** |

Plus the **utility modules** on the Main Menu:

- **User's Manual** — opens the PDF manual.
- **User Preferences** — per-user defaults (Archiving, Reports/auto-reporting, Nucleic Acids default
  sample type, UV-Vis cursor defaults, MicroArray dyes, A280 sample type, etc.). Stored in a `.log` file.
- **Utilities & Diagnostics** — a small window with three buttons: **Diagnostics**, **Calibration
  Check**, **Return to Main Menu**. Diagnostics shows an Intensity Check (red visible + black UV/IR
  spectra), serial number, detector bias, wavelength-accuracy (xenon peaks monitored). Calibration
  Check uses CF-1 potassium dichromate fluid to verify the 1 mm & 0.2 mm pathlengths.
- **Dye/Chromophore Editor** — table of dyes (Name, 1/M·cm extinction, nm peak, 260 nm %, 280 nm %).
  Predefined dyes marked with a diamond and un-editable; user can Insert/Delete/Edit/Save custom dyes.
- **Account Management** — administrator-only user manager (Level 10 / Level 5 / Default(Level 0)
  accounts, lock/unlock, password expiry).
- **Change Password** — per-user password change.

### 1.3 Key UI controls per module
See §3 (nucleic acid) and the module-specific notes below. Common structure: a spectral graph on
the **left**, a column of numeric readouts/controls on the **right**, and a common button header on
top (see §2.2).

---

## 2. Core Measurement Workflow

### 2.1 The physical measurement (sample retention system)
1. Open the **sampling arm**; pipette **1 µL** (nucleic acid) or **2 µL** (protein / cell / assay)
   onto the **lower measurement pedestal** (a polished fiber-optic end).
2. Close the sampling arm → liquid bridges the gap between **lower and upper pedestals**, forming a
   liquid column. A **pulsed xenon flash lamp** illuminates; a **2048-element linear silicon CCD
   array** reads the transmitted light (spectrometer).
3. On the PC, click **Measure**. The full spectrum is captured (~10 s cycle).
4. Open the arm, **wipe both pedestals** with a lab wipe (prevents carryover).

**Path lengths:** default gap **1 mm**; the instrument **auto-ranges to 0.2 mm** for highly
concentrated samples (auto-detected). All on-screen and archived absorbance for Nucleic Acid / A280
/ Proteins&Labels is reported as **10 mm (1 cm)-equivalent** (i.e. scaled up ×10 from the 1 mm read,
or ×50 from the 0.2 mm read). This is the key trick — see §6.

### 2.2 Common button header (top of every measurement screen)
A single horizontal toolbar, identical position in all modules, with these controls
(left→right, two rows of small grey buttons plus fields):

```
[ Measure ] [Re-blank][Print Screen][Recording  ][ status text ] [ date/time ]  [Exit]
             [ Blank  ][Print Report][Show Report ]  User [Default v]
```

- **Measure (F1)** — take a sample reading. **Grayed-out until a Blank has been taken.**
- **Blank (F3)** — measure & store a reference/blank; **clears the screen** and shows a flat line.
  "Make new BLANK Measurement" appears in the status area.
- **Re-blank (F2)** — establishes a new reference AND recomputes the *currently displayed* sample
  spectrum against it (shows "Blank Applied To displayed Spectrum"). (In older versions this was the
  original "Blank"; v3.x split them: **Blank=F3 clears**, **Re-blank=F2 keeps & re-references**.)
- **Print Screen (F4)** — print current screen to default printer (configured for Dymo Label Writer
  400 shipping labels by default, but any printer works). `File → Save Window` saves screen as `.jpg`.
- **Print Report (F5)** — print the sample report table.
- **Start Report / Recording (F6)** — toggles report logging. Default = **Recording ON** (data
  auto-logged). When ON the button reads "Recording"; toggling it reads "Start Report".
- **Show Report (F7)** — opens the Data Viewer with current report.
- **User** field — shows logged-in account.
- **Exit** — closes module; 10-second cancelable countdown; data is auto-saved regardless.
- **Menu bar:** File | Edit | Help. **Esc** exits a screen (Esc twice logs out of the module).
  **Ctrl+H** toggles context help (hover tooltips).

### 2.3 Blanking cycle (recommended at start of every session)
1. Module opens → prompt: *"Ensure sample pedestals are clean and then load a water sample. After
   loading water sample, click OK to initialize instrument."* → "Initializing Spectrometer – please
   wait."
2. Load blank (buffer/solvent/carrier), arm down, click **Blank (F3)**. A flat baseline appears.
3. Wipe pedestals.
4. Load a fresh blank aliquot as if it were a sample, click **Measure (F1)** — result should be a
   flat spectrum varying **no more than 0.050 A (10 mm-equiv.)** / **0.005 A (1 mm)**. Repeat wiping
   & measuring until flat.
5. Then measure real samples. Re-blank whenever the reference material changes.

### 2.4 Making a sample measurement
Type/scan a **Sample ID** (the ID field is "key-focused" — flashing cursor, ready for barcode
scan), load sample, click **Measure (F1)**. Spectrum + all numeric readouts update; if Recording is
on, a row is appended to the report table and the **Sample #** counter increments.

---

## 3. Nucleic Acid Measurement Screen (the flagship screen)

This is the most important screen to replicate first. Layout: **spectral graph on left ~⅔**,
**numeric readout/control panel on right ~⅓**, common button header on top, small status line
bottom-left.

### 3.1 Graph (left)
- **X axis:** Wavelength, **220–350 nm** (ticks every 10 nm: 220, 230, … 350). *(Note: the full
  instrument range is 220–750 nm and is shown in UV-Vis / MicroArray / Cell Culture screens, but the
  Nucleic Acid & A280 screens crop the plot to 220–350 nm.)*
- **Y axis:** **"10 mm Absorbance"** (10 mm-equivalent absorbance). **Auto-scaling** — but the max
  can be manually set by "swiping and typing" the top-axis number (v3.8 feature). Blank shows a flat
  line near 0.
- **Trace:** single black spectrum line (auto-ranged). The classic DNA curve peaks ~260 nm.
- **Status line (bottom-left of graph):** firmware/serial style string, e.g. `3.5.1 B 08708 -0.79/128/16`.

### 3.2 Right-hand readout panel (top→bottom)
- **Overlay control** dropdown (top-left of graph area): "Clear graph each Sample" (default) /
  "Accumulate until clear" / "Clear Now". In accumulate mode current plot is **bold**, previous
  plots in different colors, y-axis auto-scales to the highest 260 nm absorbance.
- **Sample Type** dropdown (color-keyed): **DNA-50** (dsDNA, green), **RNA-40** (RNA), **ssDNA-33**
  (ssDNA), **Other** (user constant 15–150). Default **DNA-50**. This picks the constant used in the
  concentration calc.
- **Sample ID** text box (highlighted, barcode-ready).
- **Sample #** — counter of last sample in current report.
- **λ** (wavelength selector, spin box, default 230) **/ Abs** — a movable cursor wavelength and its
  absorbance readout. *Note: this cursor value is display-only; NOT used in any calculation.*
- **A-260 10 mm path** — absorbance at 260 nm as 10 mm-equivalent (=10× the 1 mm read, 50× the
  0.2 mm read).
- **A-280 10 mm path** — absorbance at 280 nm, 10 mm-equivalent.
- **260/280** — purity ratio (see §6). ~1.8 "pure" DNA, ~2.0 "pure" RNA.
- **260/230** — secondary purity ratio; "pure" ≈ 1.8–2.2.
- **ng/µL** — the big concentration readout, in a **color-keyed box matching the Sample Type color**
  (e.g. bright green for DNA-50). This is the headline number.

### 3.3 Spectrum normalization
Baseline is auto-set to the **absorbance at 340 nm** (≈ zero); all spectra referenced off that zero.

---

## 4. Data Table / Report & Data Logging

### 4.1 Report table (Data Viewer "Report" page)
When Recording is on, each Measure appends a row. Columns (Nucleic Acid report), left→right:

```
Sample ID | Date | Time | ng/µL | A260 | A280 | 260/280 | 260/230 | Constant | Cursor Pos. | Cursor abs. | 340 raw | Measurement Type
```

- **Measurement Type** = `Measure` / `Blank` / `Reblank` (identifies each archived row).
- Columns are configurable via **Configure Report** (Show All / Move Up / Move Down / Delete;
  reorder by drag). Column set differs per module (protein modules show mg/mL, standards, etc.).
- **Report Name** (user text), **Test Type** (auto = module name), **Date/Time** (auto).
- **Report Full Mode** dropdown: `Ignore` / `Save` / `Print` / `Save and Print` — action taken when
  the report reaches **Max Report Size** (default **200** rows; a 32-sample buffer exists per report).

### 4.2 Archiving & export
- **All data is auto-logged to an archive file** the moment each measurement completes (no user
  action). Root: `C:\NanoDrop Data`.
- **Hierarchy:** `C:\NanoDrop Data\<User name>\<Application Module>\<file>` where module folders are
  BCA Protein, Bradford, Cell Culture, Lowry, MicroArray, Nucleic Acid, Protein A-280, Proteins &
  Labels, UV-Vis, UV-Vis HiAbs.
- **File format:** one file per **calendar day** per module; filename = module name + date, e.g.
  `Nucleic Acid 2007 06 04 v3.5.ndj`. Extension **`.ndj`** — a **tab-delimited** file readable by
  the built-in **Data Viewer** and by **Microsoft Excel** (older `.ndt` files auto-open in Excel).
- Archived absorbance is stored at the **on-screen path basis**: **10 mm (1.0 cm)** for Nucleic
  Acid / A280 / Proteins&Labels; **1 mm (0.1 cm)** for MicroArray / UV-Vis / BCA / Bradford / Lowry /
  Cell Culture; **0.1 mm** for high-absorbance UV-Vis HiAbs.
- **Data Viewer** (also a Main-Menu module) has **Plots / Report / Standards** tabs, can import
  `.ndj` files, re-plot, reconfigure columns, and **Save/Export** ("Full Report" = reloadable `.ndv`;
  "Export Report Table Only" / "Export Report & Standards Tables" = tab-delimited text for Excel,
  written to `C:\NanoDrop Data\Reports`).
- **Duplicate data storage** to a second path is available via User Preferences → Archiving.

---

## 5. Screenshots — where to find & what they look like

All the following are embedded as screenshots **in the local v3.8 manual PDF** (best source, high
detail). Page numbers are the manual's section pages.

| Screen | Manual location | Description |
|---|---|---|
| **Main Menu** | §3-2 | Title "NanoDrop 1000 3.7", File/Help menu, User dropdown, 3 columns of grey square buttons + wide EXIT. Grey Win32 look. |
| **Nucleic Acid — blank** | §4-1 | Flat baseline, empty readouts (NaN), Sample Type "RNA-40", graph 220–350 nm. |
| **Nucleic Acid — measured** | §5-1 | Classic DNA peak ~260 nm, Sample Type "DNA-50" (green), ng/µL in green box (e.g. 1950.9), 260/280=1.90, 260/230=2.22. |
| **Nucleic Acid — overlay** | §5-2 | Multiple colored spectra, "Accumulate until clear", bold current plot. |
| **MicroArray** | §6-2 | Graph 220–750 nm, green & red vertical dye cursor lines, Dye1/Dye2 (Cy3/Cy5) Abs Norm + pmol/µL, ng/µL box. |
| **UV-Vis** | §7-1 | Full 220–750 nm, two movable cursors (λ1/Abs1, λ2/Abs2), Baseline cursor, Max Absorbance, Normalize + HiAbs checkboxes. |
| **Protein A280** | §8-1/8-2 | 220–350 nm, Sample Type color-keyed (BSA=pink, IgG=blue, Lysozyme=yellow, 1Abs=1mg/mL=green), mg/mL box, 260/280. |
| **Proteins & Labels** | §9-1 | 220–750 nm, Baseline Type dropdown (750 nm), Dye1, Norm Abs, Abs ratio, mg/mL + µM. |
| **BCA / Bradford / Lowry / Pierce 660** | §10–13 | Standard-curve workflow: 3 steps (Reference → Standards → Samples); a standards table + standard-curve plot window. |
| **Cell Cultures** | §14-1 | 250–700 nm, fixed 600 nm cursor + movable user cursor, Baseline, 600 nm Abs readout. |
| **Data Viewer (Plots/Report/Standards)** | §15 | Tabbed report table & multi-plot graph. |
| **Diagnostics / Calibration Check** | §16–17 | Intensity check spectra; CF-1 target-absorbance entry. |
| **Dye/Chromophore Editor** | §3-5 | Dye list table with diamond-marked predefined dyes. |
| **Account Manager / User Account Setup** | §3-4/3-5 | User table & edit dialog. |

**External screenshot sources (web):**
- Software Informer hosts ND-1000 screenshots and the 3.8 installer listing:
  - https://nanodrop-1000.software.informer.com/screenshot/
  - https://nanodrop-1000.software.informer.com/3.8/
  - https://nanodrop-nd-1000.software.informer.com/
- Public copies of the manual (with all embedded screenshots):
  - v3.8 (official, identical to local): https://documents.thermofisher.com/TFS-Assets/CAD/manuals/nd-1000-v3.8-users-manual-8%205x11.pdf
  - v3.8 mirror: https://lab.vanderbilt.edu/wp-content/uploads/sites/21/public_files/nd-1000-v3.8-users-manual-8%205x11.pdf
  - v3.7: https://www.ufsm.br/app/uploads/sites/672/2025/07/Nanodrop-ND-1000-v3.7-Users-manual.pdf
  - v3.5: https://www.marshallscientific.com/v/vspfiles/files/manuals/ND-1000.pdf
  - v3.3: https://www.ualberta.ca/en/biological-sciences/media-library/services/mbsu/nd-1000-users-manual.pdf
  - v3.1: https://www.ualberta.ca/en/biological-sciences/media-library/mbsu/nanodrop-spec/nd1000v31usersmanual.pdf
- Lab how-to guides with annotated screenshots:
  - https://frederick.cancer.gov/sites/default/files/2022-03/Operation_of_the_Nanodrop_ND1000_Spectrophotometer.pdf
  - https://www.science.smith.edu/cmbs/wp-content/uploads/sites/36/2015/09/How-to-Use-Guide-for-the-Nanodrop-Spectrophotometer.pdf
  - https://www.bio.davidson.edu/projects/gcat/protocols/NanoDrop_tip.pdf (260/280 & 260/230 explainer)

**Color scheme / look-and-feel notes for replication:**
- Overall **Windows 2000/XP classic grey** (`#ECE9D8`-ish window face, 3-D beveled grey buttons,
  black text, `MS Sans Serif` ~8 pt). Title bar is the standard XP blue/grey gradient.
- **Sample-type / result boxes are color-keyed** and this coloring carries into the concentration
  readout box: DNA-50 = **green**, RNA-40 / ssDNA-33 have their own keys; A280: 1Abs=1mg/mL=**green**,
  BSA=**pink/magenta**, IgG=**light blue**, Lysozyme=**yellow**.
- Graph: white plot area, light grey/green gridlines, black axis labels, black spectrum trace
  (colored traces only in overlay/multi-plot modes; MicroArray uses green & red dye cursor lines).
- Windows are **small and fixed-ish** (designed for 1024×768); the measurement window is roughly
  ~700×500 px. Not resizable in a modern responsive sense.

---

## 6. Calculations — constants, ratios, Beer-Lambert with modified path length

### 6.1 Absorbance from intensities (blanking)
```
Absorbance = -log10( Intensity_sample / Intensity_blank )
```
Both the sample and the stored blank light intensities (per wavelength) are needed.

### 6.2 Path-length trick (10 mm-equivalent)
The instrument physically reads at **1 mm** (or auto-ranged **0.2 mm**). All Nucleic Acid / A280 /
Proteins&Labels values are reported as if measured at a standard **10 mm** cuvette:
```
A(10 mm-equiv) = 10 × A(1 mm read)      (= 50 × A(0.2 mm read))
```
So the instrument measures samples up to **50×** more concentrated than a standard 10 mm cuvette
spectrophotometer.

### 6.3 Beer-Lambert (general)
```
A = E · b · c
```
where `E` = molar absorptivity (L·mol⁻¹·cm⁻¹), `b` = path length (cm), `c` = concentration (mol/L).

### 6.4 Nucleic acid concentration (modified Beer-Lambert)
Uses a mass extinction coefficient `e` in **ng·cm/µL**, rearranged:
```
c (ng/µL) = (A · e) / b
```
- `A` = absorbance at 260 nm (the 10 mm-equivalent A260 is used with b = 1 cm; equivalently the raw
  1 mm A260 with b = 0.1 cm — same result).
- `e` = the **constant** selected by Sample Type:

| Sample Type | Constant `e` (ng·cm/µL) |
|---|---|
| **dsDNA (DNA-50)** | **50** |
| **ssDNA (ssDNA-33)** | **33** |
| **RNA (RNA-40)** | **40** |
| **Other** | user value **15–150** |

Concretely, the headline number is effectively `ng/µL = A260(10mm-equiv) × constant` (with the
340 nm baseline subtracted: `A260 − A340`).

### 6.5 Purity ratios
```
260/280 = A260 / A280      (≈1.8 pure DNA, ≈2.0 pure RNA)
260/230 = A260 / A230      (secondary purity; pure ≈ 1.8–2.2)
```
Factors affecting 260/280 (from the troubleshooting section — useful to document but not needed for
the calc): sample pH (acidic under-reports by 0.2–0.3, basic over-reports by 0.2–0.3), wavelength
accuracy (±1 nm shift → ~0.2 change), and nucleotide composition (per-base 260/280: G 1.15, A 4.50,
C 1.51, U 4.00, T 1.47 — the observed ratio ≈ weighted average).

### 6.6 Protein A280 concentration
```
c (mg/mL) = (A280 − A340) / (ε_mass · b)     [conceptually A = ε_mass · b · c]
```
Six selectable sample types (color-keyed), each with a **1% (10 mg/mL) mass extinction coefficient**
`ε (0.1%)` at 280 nm:

| A280 Sample Type | Basis |
|---|---|
| **1 Abs = 1 mg/mL** | generic 0.1% solution → A280 = 1.0 at 10 mm |
| **BSA** | mass ext. coeff **6.7** |
| **IgG** | **13.7** |
| **Lysozyme** | **26.4** |
| **Other protein (E1%)** | user mass ext. coeff (L·g⁻¹·cm⁻¹), default **26.40** |
| **Other protein (E & MW)** | user molar ε (×1000, max 9999) + MW in kDa (×1000, max 99999) |

Baseline auto-normalized at **340 nm** (optionally off). A280 auto-ranges to 0.2 mm for high conc.

### 6.7 Fluorescent-dye (MicroArray / Proteins & Labels) concentration
Standard Beer-Lambert `A = E·b·c` with per-dye extinction coefficient and peak wavelength; result in
pmol/µL (MicroArray) or µM (Proteins & Labels). Dye absorbance is normalized at **750 nm**. Built-in
dyes and their extinction coefficients (L·mol⁻¹·cm⁻¹) / peak (nm):

| Dye | ε (L/mol·cm) | λ (nm) |
|---|---|---|
| Cy3 | 150 000 | 550 |
| Cy5 | 250 000 | 650 |
| Cy3.5 | 150 000 | 581 |
| Cy5.5 | 250 000 | 675 |
| Alexa Fluor 488 | 71 000 | 495 |
| Alexa Fluor 546 | 104 000 | 556 |
| Alexa Fluor 555 | 150 000 | 555 |
| Alexa Fluor 594 | 73 000 | 590 |
| Alexa Fluor 647 | 239 000 | 650 |
| Alexa Fluor 660 | 132 000 | 663 |

Each dye also carries **260 nm %** and **280 nm %** correction factors (dye absorbance contribution
at those wavelengths, subtracted from the nucleic-acid / protein A260/A280). The MicroArray nucleic
acid conc. uses `A260 − A340` × nucleic-acid constant (default ssDNA-33 for MicroArray).

### 6.8 Colorimetric assays (BCA/Bradford/Lowry/Pierce 660)
No fixed constant — a **standard curve** is built each run: measure **Reference** (reagent + no
protein = "0"), then up to **7 standards** (up to 5 replicates each), then **samples**. Unknowns
computed by **linear point-to-point interpolation** or **polynomial** fit. Measured wavelengths:
BCA **562 nm** (norm 750), Bradford **595 nm** (norm 750), Lowry **650 nm** (norm 405), Pierce
**660 nm**. Standard curves can be saved/loaded (`.ndv`).

### 6.9 Instrument specs (appendix — for realistic simulation)
Sample 1 µL; path 1 mm (auto 0.2 mm); xenon flash lamp; 2048-element linear Si CCD; **wavelength
range 220–750 nm**; wavelength accuracy 1 nm; resolution 3 nm (FWHM); absorbance precision 0.003 A
(1 mm); absorbance range 0.02–75 (10 mm-equiv.); NA detection limit 2 ng/µL; max 3700 ng/µL (dsDNA);
cycle time ~10 s. Wavelength is auto-calibrated each start from known xenon peaks (e.g. 484.0, 290.7,
392.5, 803.2 nm).

---

## 7. Layout Sketches (for Slint replication)

### 7.1 Main Menu screen
```
┌─ NanoDrop 1000 3.8 ─────────────────────────────[_][□][X]┐
│ File   Help                                              │
│                                                          │
│   User  [ Default            ▼]           ┌───────────┐  │
│                                           │  User's   │  │
│  ┌───────────┐  ┌───────────┐             │  Manual   │  │
│  │  Nucleic  │  │  Protein  │             └───────────┘  │
│  │   Acid    │  │   A280    │             ┌───────────┐  │
│  └───────────┘  └───────────┘             │   User    │  │
│  ┌───────────┐  ┌───────────┐             │Preferences│  │
│  │ MicroArray│  │ Proteins &│             └───────────┘  │
│  │           │  │  Labels   │             ┌───────────┐  │
│  └───────────┘  └───────────┘             │Utilities &│  │
│  ┌───────────┐  ┌───────────┐             │Diagnostics│  │
│  │  UV-Vis   │  │  Protein  │             └───────────┘  │
│  │           │  │   BCA     │             ┌───────────┐  │
│  └───────────┘  └───────────┘             │Dye/Chromo-│  │
│  ┌───────────┐  ┌───────────┐             │phore Editor│ │
│  │   Cell    │  │  Protein  │             └───────────┘  │
│  │  Cultures │  │  Bradford │             ┌───────────┐  │
│  └───────────┘  └───────────┘             │  Account  │  │
│  ┌───────────┐  ┌───────────┐             │Management │  │
│  │   Data    │  │  Protein  │             └───────────┘  │
│  │  Viewer   │  │   Lowry   │             ┌───────────┐  │
│  └───────────┘  └───────────┘             │  Change   │  │
│                 ┌───────────┐             │ Password  │  │
│                 │  Protein  │             └───────────┘  │
│                 │Pierce 660nm│                           │
│                 └───────────┘                            │
│                 ┌───────────┐                            │
│                 │    EXIT   │                            │
│                 └───────────┘                            │
└──────────────────────────────────────────────────────────┘
```

### 7.2 Nucleic Acid measurement screen
```
┌─ Nucleic Acids ─────────────────────────────────────────────────[_][□][X]┐
│ File  Edit  Help                                                          │
│ ┌──────┐ [Re-blank ][Print Screen][Recording ] Measurement complete       │
│ │Measure│ [ Blank   ][Print Report][Show Report]  6/14/2007 1:13 PM  [Exit]│
│ └──────┘                                  User [ Default ▼]               │
│                                                                           │
│  Overlay control [Clear graph each Sample ▼]      Sample Type [ DNA-50 ▼] │
│  ┌──────────────────────────────────────────┐    ┌ (green)                │
│ 43│              ╱‾‾╲                        │    Sample ID [ dsDNA      ] │
│ 40│            ╱      ╲                       │                            │
│ 35│           ╱        ╲                      │    Sample #        [  3  ] │
│ 30│          ╱          ╲                     │  λ [230▲▼] nm  Abs [17.554]│
│ 25│         ╱            ╲___                  │  A-260 10 mm path  [35.019]│
│2A0│        ╱                 ‾‾‾‾───___        │  A-280 10 mm path  [20.576]│
│1B0│_______╱                          ‾‾‾‾──__ │       260/280      [ 1.90 ]│
│ s5│                                           │       260/230      [ 2.22 ]│
│ o0│                                           │                            │
│ r-4│──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬──┬─┤ │  ng/µL   ┌──────────────┐  │
│    220 240 260 280 300 320 340 350            │          │   1950.9     │  │
│         Wavelength nm                         │          │  (green box) │  │
│  3.5.1 B 08708 -0.79/128/16                   │          └──────────────┘  │
└───────────────────────────────────────────────────────────────────────────┘
```
Left ≈ ⅔ width (graph, X = 220–350 nm, Y = "10 mm Absorbance", auto-scaled). Right ≈ ⅓ width, a
vertical stack of labeled numeric fields. The **ng/µL** box and **Sample Type** dropdown share a
color key (green for DNA-50). Header toolbar spans the top; tiny firmware status line bottom-left.

### 7.3 Other measurement screens (deltas from Nucleic Acid)
- **A280:** same 220–350 nm layout; Sample Type = six protein options (color-keyed);
  bottom box = **mg/mL**; shows **A280 10 mm path** and **260/280**; "340 nm normalization" checkbox.
- **MicroArray / Proteins & Labels / UV-Vis / Cell Cultures:** graph widened to **220–750 nm**
  (Cell Cultures 250–700). Add **Max Absorbance** spin box (manual Y-scale). MicroArray adds Dye1/
  Dye2 blocks (Abs Norm + pmol/µL) and green/red vertical dye cursor lines. UV-Vis adds two cursors
  (λ1/λ2) + movable Baseline cursor + Normalize/HiAbs checkboxes. Cell Cultures adds fixed 600 nm
  cursor + user cursor + 600 nm Abs.
- **BCA/Bradford/Lowry/Pierce:** left graph + right "Measurement Type" (Sample/Standards) panel with
  a **Reference & Standards table**, Replicate #, Reset All (F11)/Reset 1 (F12), a "View Standard
  Curve (F8)" button opening a separate standard-curve plot window, and mg/mL or µg/mL readout.

---

## 8. Implementation priorities for the replica
1. **Main Menu launcher** (§7.1) + **Nucleic Acid screen** (§7.2) first — these define the app.
2. Common button header with F1/F2/F3 keybindings and the **Blank-before-Measure gating** (Measure
   grayed until a Blank exists) is core to the UX.
3. Concentration math: `ng/µL = (A260−A340)×constant` with constants {DNA 50, ssDNA 33, RNA 40,
   Other 15–150}; ratios 260/280 & 260/230; 10 mm-equivalent scaling (×10 from 1 mm, ×50 from 0.2 mm).
4. Report table + `.ndj` tab-delimited archiving under `NanoDrop Data\<user>\<module>\<module date>`.
5. Color-keyed sample-type/result boxes and the grey MS-Sans-Serif Win32 aesthetic.

---

## Sources
- **Local:** `nd-1000-v3.8-users-manual.pdf`, `NanoDrop 1000 Software release version notes.pdf`,
  `Calibration Check Instructions.pdf`, `ND-1000 Cleaning Procedure.pdf`, `Configuration.ini`,
  `ND-1000 V3.8.1.ini` (all in `ext_software/NanoDrop/ND-1000 V3.8.1/`).
- [ND-1000 v3.8 User's Manual (Thermo Fisher)](https://documents.thermofisher.com/TFS-Assets/CAD/manuals/nd-1000-v3.8-users-manual-8%205x11.pdf)
- [ND-1000 v3.8 manual mirror (Vanderbilt)](https://lab.vanderbilt.edu/wp-content/uploads/sites/21/public_files/nd-1000-v3.8-users-manual-8%205x11.pdf)
- [ND-1000 v3.7 User's Manual](https://www.ufsm.br/app/uploads/sites/672/2025/07/Nanodrop-ND-1000-v3.7-Users-manual.pdf)
- [ND-1000 v3.5 User's Manual (Marshall Scientific)](https://www.marshallscientific.com/v/vspfiles/files/manuals/ND-1000.pdf)
- [ND-1000 v3.3 User's Manual (U Alberta)](https://www.ualberta.ca/en/biological-sciences/media-library/services/mbsu/nd-1000-users-manual.pdf)
- [ND-1000 v3.1 User's Manual (U Alberta)](https://www.ualberta.ca/en/biological-sciences/media-library/mbsu/nanodrop-spec/nd1000v31usersmanual.pdf)
- [NanoDrop 1000 Software Release Notes v3.8.1](https://documents.thermofisher.com/TFS-Assets/CAD/manuals/NanoDrop-1000-Software-Release-Notes-v3-8-1.pdf)
- [Software Informer — ND-1000 screenshots](https://nanodrop-1000.software.informer.com/screenshot/)
- [Software Informer — ND-1000 3.8](https://nanodrop-1000.software.informer.com/3.8/)
- [Operation of the NanoDrop ND1000 (Frederick Nat'l Lab)](https://frederick.cancer.gov/sites/default/files/2022-03/Operation_of_the_Nanodrop_ND1000_Spectrophotometer.pdf)
- [How to Use the Nanodrop (Smith College)](https://www.science.smith.edu/cmbs/wp-content/uploads/sites/36/2015/09/How-to-Use-Guide-for-the-Nanodrop-Spectrophotometer.pdf)
- [260/280 & 260/230 Ratios explainer (Davidson/GCAT)](https://www.bio.davidson.edu/projects/gcat/protocols/NanoDrop_tip.pdf)
- [Thermo Fisher NanoDrop software page](https://www.thermofisher.com/us/en/home/industrial/spectroscopy-elemental-isotope-analysis/molecular-spectroscopy/uv-vis-spectrophotometry/instruments/nanodrop/software.html)
