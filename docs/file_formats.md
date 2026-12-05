# NanoDrop ND-1000 (v3.x) File Formats

Reverse-engineering notes for building compatible readers/writers in Rust for an
open-source replacement of the Thermo/NanoDrop Technologies **ND-1000 v3.8.1**
operating software.

Legend:
- **[PROVEN]** = extracted directly from the shipped binary/manual in this repo.
- **[INFERRED]** = from web sources, third-party parsers, or reasoning; needs a
  real sample file to confirm exact bytes/columns.

Primary local evidence:
- `ext_software/NanoDrop/ND-1000 V3.8.1/ND-1000 V3.8.1.exe` (LabVIEW-built Win32 app; `strings` dump)
- `ext_software/NanoDrop/ND-1000 V3.8.1/nd-1000-v3.8-users-manual.pdf` (Section 15 "Archived Data and Data Viewer")
- `ext_software/NanoDrop/ND-1000 V3.8.1/ND-1000 V3.8.1.ini` (`SilentDatalogConvert=True`)
- `ext_software/NanoDrop/ND-1000 V3.8.1/Configuration.ini`
- `ext_software/NanoDrop/ND-1000 V3.8.1/OOIDrv32.dll` (Ocean Optics USB2000 driver)

---

## 0. Big picture

The application is a **LabVIEW** program driving an **Ocean Optics USB2000**
CCD spectrometer (`OOIDrv32.dll`). It measures a full spectrum **220–750 nm**
[PROVEN: manual §1 "full spectrum (220nm-750nm)"; VI names `Pick off wavelengths
220 to 750 nm.vi`, `Accesses 220 - 750nm Spectral Scan`].

All measurement data is auto-logged to plain **tab-delimited text** archive files
on the PC under `C:\NanoDrop Data\`. There is no proprietary binary container for
the measurement data itself — the "binary-looking" files (`.ndf`) are only *report
layout templates*, and `.log` files are *user/account/preferences*.

Application modules (each gets its own archive file / column set) [PROVEN, manual §3/§15]:
`Nucleic Acid`, `MicroArray`, `UV-Vis`, `UV-Vis HiAbs`, `Cell Cultures`,
`Protein A280`, `Proteins & Labels`, `Protein BCA`, `Protein Bradford`,
`Protein Lowry`, `Pierce 660 nm`.

---

## 1. File types the software reads / writes

| Ext | Role | Text/Binary | Delimiter | Notes |
|-----|------|-------------|-----------|-------|
| `.ndj` | **Primary daily archive / datalog** (current v3.2+ format). One file per user per module per calendar day. | Text | Tab (`\t`) | Windows ANSI (CP-1252). Named `<Module> <YYYY MM DD>.ndj`, e.g. `Nucleic Acid 2007 06 04.ndj`. Openable directly in Excel. [PROVEN, manual §15] |
| `.ndt` | **Legacy archive** from earlier software versions. | Text | Tab | Superseded by `.ndj`; converted on first run. VIs: `Parse ndt file column headers.vi`, `Return data start column index for ndt.vi`. [PROVEN] |
| `.ndv` | **Data Viewer "Full Report" export** (reloadable into Data Viewer; also opened in Excel). | Text | Tab | Has a **4-row preamble** before the column-header row. Report saves live in `C:\NanoDrop Data\Reports`. [PROVEN manual §15 "Reports are saved in an .ndv format"; 4-row preamble confirmed by 3 independent R parsers] |
| `.ndf` | **Report FORMAT template** (which columns appear & their order per module). NOT measurement data. | Binary (LabVIEW config cluster) | — | e.g. `Standard Nucleic Acid report format.ndf`, `Default Nucleic Acid report format.ndf`, one per module. Saved via "Save Report Format". [PROVEN] |
| `.log` | **User accounts / preferences / passwords** (e.g. `Passwords.log`). NOT measurement data. | Text | — | Manual §3: "User preferences are stored in a '.log' file." Preserve across upgrades. [PROVEN] |
| `.ini` | App config. `ND-1000 V3.8.1.ini` (fonts + `SilentDatalogConvert=True`), `Configuration.ini` (manual filename). | Text | INI | [PROVEN, local files] |
| `.jpg` | Calibration-check screenshot `Calibration check %Y%m%d %H%M%S.jpg`. | Binary | — | [PROVEN] |
| `.xls` | One reference in strings; report can be saved for spreadsheet use. | — | — | Likely just a suggested save target, not a native writer. [INFERRED] |

### The "Archive File (Auto-)Converter" / `SilentDatalogConvert`
[PROVEN — binary strings + manual §15]

- On first launch, the app scans `C:\NanoDrop Data` and **silently converts**
  older-format archives (`.ndt` and older `.ndj`) to the current v3.8 `.ndj`
  layout. `SilentDatalogConvert=True` in the INI enables the silent auto-run.
  Strings: `Archive File Auto-Converter`, `Archive File Converter`,
  *"This utility program converts ND-1000 archive files created with a previous
  version of the operating software to the current version 3.8 data format. New
  files are created in the same folder as the source files. The original files
  are left unchanged."*
- Files **outside** `C:\NanoDrop Data` must be converted manually via the
  converter reachable from the Data Viewer's Import page.
- **Compatibility implication:** the data-start row and column set are
  **version-dependent**. The app literally has VIs
  `Determine ND-1000 software version.vi`,
  `Search for software version in header.vi`,
  `Search for software version in 2-D array v2.vi`,
  `Return data start row index for software ver.vi`,
  `ND-1000 software version enum.ctl`, and the error
  *"Unable to determine data file software version."* A robust reader must
  **detect the version from a header preamble and locate the column-header row**
  rather than assuming a fixed offset.

### Storage hierarchy [PROVEN, manual §15]
```
C:\NanoDrop Data\<User name>\<Application Module>\<Module> <YYYY MM DD>.ndj
C:\NanoDrop Data\Reports\                     (saved .ndv / spreadsheet reports)
```
Optional user-configured "Duplicate Data Folder" mirrors the archive.

---

## 2. Tabular schema — the archive / report columns

### 2a. Nucleic Acid archive header — EXACT [PROVEN]
Recovered verbatim from a tab-delimited header literal inside the EXE. Fields in
order (tab-separated):

| # | Column header | Meaning | Type / unit |
|---|---------------|---------|-------------|
| 1 | `Sample ID` | User-entered sample name | string |
| 2 | `User ID` | Logged-in user | string |
| 3 | `Date` | Measurement date (locale format, e.g. `8/24/2004`) | string/date |
| 4 | `Time` | Measurement time (e.g. `12:58 PM`) | string/time |
| 5 | `ng/ul` | Nucleic-acid concentration | float, ng/µL |
| 6 | `A260` | Absorbance at 260 nm (10 mm normalized) | float |
| 7 | `A280` | Absorbance at 280 nm (10 mm normalized) | float |
| 8 | `260/280` | Purity ratio | float |
| 9 | `260/230` | Purity ratio | float |
| 10 | `Constant` | Analysis constant (dsDNA=50, RNA=40, ssDNA=33, or user "Other") | float |
| 11 | `Cursor Pos.` | User cursor wavelength | float, nm |
| 12 | `Cursor abs.` | Absorbance at cursor position | float |
| 13 | `340 raw` | Raw absorbance at 340 nm (baseline/bichromatic ref) | float |
| 14 | `Measurement Type` | `Measure` \| `Blank` \| `Reblank` | enum string |
| 15 | `Serial #` | USB2000 instrument serial number | string |
| 16 | `Config.` | Instrument/software configuration string | string |
| 17…N | `220.0`, `221.0`, `222.0`, … `750.0` | Full absorbance spectrum, one column per nm | float per column |

`Measurement Type` semantics [PROVEN, manual §15 Note 2]: `Measure` = normal
measurement using stored blank; `Blank` = the initial blank; `Reblank` =
re-analysis against a new blank.

> Note: header uses ASCII `ng/ul` (not `µL`). Concentration/absorbance path
> normalization differs by module (see §3).

### 2b. Other modules [PROVEN tokens; INFERRED full order]
The metadata columns before the spectrum differ per module and are generated
dynamically by per-module VIs (`Format string for NA/A280/UV-vis/cell culture/
Protein Array/… log file row.vi`). The **spectrum block (`220.0…750.0`) is common
to all**. Column tokens recovered from the binary:

- **Protein A280 / Proteins & Labels:** dye block
  `Dye 1 name  Dye 1 nm  Dye 1 abs.  Dye1 uM  Dye 2 name  Dye 2 nm  Dye 2 abs.  Dye2 uM`,
  plus `10mm Absorbance`, `1 mm Absorbance`, `mg/ml`, protein constant/E1% factor
  ("multiply A280 to obtain concentration (mg/ml)").
- **MicroArray:** `Normalized Absorbance (10mm) at Dye 1 maximum`,
  `… Dye 2 maximum`, `260 % cor.`, `340 nm normalization`.
- **UV-Vis / HiAbs:** two cursor columns (λ1 default 300 nm, λ2 default 700 nm),
  `10mm`/`1 mm`/`0.1 mm` absorbance variants.
- **Standard-curve modules (BCA/Bradford/Lowry/Pierce 660/Cell Culture):**
  a standards block:
  `Std Curve  Ref conc  Ref abs  Std 1 conc  Std 1 abs  …  Std 7 conc  Std 7 abs  Std Curve`
  (up to 7 standard points), stored on the Data Viewer "Standards" page.

**Confirm with a real sample file per module** to lock exact order and any
module-specific extras.

### 2c. `.ndv` report preamble [PROVEN via 3 parsers]
The Data Viewer Full Report `.ndv` has **4 header/preamble rows** (Test Type,
Date/time, Report Name, and a spacer/units row) **before** the tab-delimited
column-header row; data rows follow. All three independent R parsers do
`read.delim(..., skip = 4, header = TRUE)`. The raw daily `.ndj` archive is
"directly" tab-delimited (column header at/near the top after any version line) —
**the exact `.ndj` preamble length is version-dependent and needs a real file to
confirm** (the binary's `Return data start row index for software ver.vi`
implies a variable offset).

---

## 3. How the full per-sample spectrum is stored [PROVEN]

- **One row per measurement**, and the spectrum is stored **wide**: one column
  per wavelength, header = the wavelength as a float string (`220.0`, `221.0`, …).
- Range **220.0 → 750.0 nm at 1.0 nm step** ⇒ **531 spectral columns**
  (manual + VI evidence). The binary's embedded header *template* is truncated at
  `350.0` by the string extraction, but 1.0 nm spacing is proven and the 750 nm
  upper bound is proven from the manual and the wavelength-pickoff VIs.
  *(Exact count/step to be reconfirmed against a real file — some builds may
  differ slightly.)*
- Values are **absorbance normalized to a path length that depends on the module**
  [PROVEN, manual §15 Note 1]:
  - **10 mm (1.0 cm):** Nucleic Acid, Protein A280, Proteins & Labels.
  - **1 mm (0.1 cm):** MicroArray, UV-Vis, BCA, Bradford, Lowry, Cell Culture.
  - **0.1 mm:** UV-Vis HiAbs (high-absorbance).
- The manual states the spectrum can be re-plotted directly from these wavelength
  columns; scalar results (A260 etc.) are just picked-off/derived values also
  stored in the metadata columns.

---

## 4. Existing open-source parsers (validate against these)

| Project | Lang | Reads | What it confirms | URL |
|---------|------|-------|------------------|-----|
| **picar0504/Nanodrop** | R | `.ndv` | `sep="\t"`, `skip=4`, cols `Sample.ID, ng.ul, X260.280, X260.230`, spectrum `X220:X303` | https://github.com/picar0504/Nanodrop/blob/master/Nanodrop.R |
| **DropInBiofuels/BioInformatics** | R | `.ndv` | Same pattern (`skip=4`, tab, `X220:X303`) | https://github.com/DropInBiofuels/BioInformatics/blob/master/NanoDrop.R |
| **alegione/NanoDropPlotter** | R/Shiny | `.ndv` | `read.delim(skip=4)`, `X220:ncol()` (uses full spectrum), plot limits 220–350 | https://github.com/alegione/NanoDropPlotter |
| **Close-your-eyes/plexr** `read_nanodrop()` | R | report tsv + spectra tsv | Reads reports and spectra separately, merges; confirms tsv | https://rdrr.io/github/Close-your-eyes/plexr/man/read_nanodrop.html |
| leesjohn blog Perl script | Perl | `.ndv` → CSV | `.ndv` is tab-delimited, multiple spectra per file | https://leesjohn.wordpress.com/2013/03/13/converting-ndv-files-into-csv-for-the-uvvis-nanodrop-spectrometers/ |
| Gillingham-Lab/tbwk-opener | Python | `.tbwk` | **NanoDrop 2000, NOT ND-1000** — different (binary `.tbwk`). Reference only. | https://github.com/Gillingham-Lab/tbwk-opener |

Note: the R parsers only *subset* `X220:X303` for DNA plotting — that is their
choice, not the file's extent; NanoDropPlotter reads `X220:ncol` (all columns),
consistent with the file carrying the full 220–750 nm spectrum.

Other reference manuals (older versions, useful for cross-version schema):
- v3.8 manual (Thermo): https://documents.thermofisher.com/TFS-Assets/CAD/manuals/nd-1000-v3.8-users-manual-8%205x11.pdf
- v3.3 manual: https://www.ualberta.ca/en/biological-sciences/media-library/services/mbsu/nd-1000-users-manual.pdf
- v3.5 manual: https://cores.imp.ac.at/fileadmin/additional_pages/core_facilities/genomics/Protocols/Genomics_Equipment_Protocols/Detection/NanoDrop_Spectrophotometer.pdf
- v3.8.1 release notes: https://documents.thermofisher.com/TFS-Assets/CAD/manuals/NanoDrop-1000-Software-Release-Notes-v3-8-1.pdf
- ManualsLib "Archive File Converter" page: https://www.manualslib.com/manual/1219488/Nanodrop-Nd-1000.html?page=46

---

## 5. Proposed Rust representation + reader/writer strategy

### Data model

```rust
/// Which application module produced the file (drives the metadata column set).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Module {
    NucleicAcid, MicroArray, UvVis, UvVisHiAbs, CellCultures,
    ProteinA280, ProteinsAndLabels, ProteinBca, ProteinBradford,
    ProteinLowry, Pierce660,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasurementType { Measure, Blank, Reblank }

/// One measurement row.
pub struct Measurement {
    pub sample_id: String,
    pub user_id: String,
    pub datetime: String,          // keep raw "Date"+"Time" strings for round-trip; parse lazily
    pub measurement_type: MeasurementType,
    pub serial: String,            // "Serial #"
    pub config: String,            // "Config."
    /// Module-specific scalar results, kept as ordered key->value to preserve
    /// unknown/extra columns for lossless round-trip.
    pub metrics: indexmap::IndexMap<String, String>, // e.g. "ng/ul","A260","260/280","Constant","340 raw",...
    /// Full spectrum aligned to `Archive::wavelengths`.
    pub spectrum: Vec<f64>,
}

pub struct Archive {
    pub module: Module,
    pub software_version: Option<String>, // parsed from preamble if present
    pub wavelengths: Vec<f64>,            // e.g. 220.0..=750.0 step 1.0
    pub column_order: Vec<String>,        // full header, verbatim, for exact rewrite
    pub preamble: Vec<String>,            // raw preamble lines (.ndv=4 rows; .ndj=version line[s])
    pub rows: Vec<Measurement>,
}
```

### Reader strategy
1. **Read as bytes, decode Windows-1252** (LabVIEW/Win ANSI), not UTF-8. Handle
   both `\r\n` and `\n`.
2. **Detect layout by scanning for the column-header row** — the line whose first
   field is `Sample ID` (or that contains `Date\tTime\t…`). Everything above it is
   preamble; capture it (and any `software version` token) verbatim. This handles
   the version-dependent data-start offset instead of hard-coding `skip=4`.
3. **Split header into metadata columns vs spectrum columns**: a column is a
   spectrum column iff its header parses as a float (`220.0`…). Build
   `wavelengths` from those; keep everything else as ordered metadata keys.
4. Parse each data row: map metadata by header name (tolerant of locale decimal/
   thousands, empty cells), parse spectrum floats in order. Store the raw header
   order in `column_order` so a writer can reproduce it exactly.
5. `.ndf` (report templates) and `.log` (preferences) are **separate, lower
   priority** LabVIEW binary/config formats — only needed if we want to honor
   saved report layouts; defer until we have samples.

### Writer strategy (round-trip)
- Re-emit preamble lines verbatim, then `column_order` joined by `\t`, then rows.
- Format numbers to match observed precision (results appear space-padded/fixed
  in sample data, e.g. ` 1.64 `; confirm exact `%` format strings from a real
  file — the binary uses per-module `Format string for … log file row.vi`).
- Emit CRLF line endings and CP-1252 to stay Excel/Data-Viewer compatible.
- Preserve `Serial #`/`Config.` and any unknown columns so the file re-imports
  into the original Data Viewer.

### What still needs a REAL sample file to confirm
1. Exact spectrum extent/step in the file (proven 220→750 @1 nm from manual/VIs;
   verify column count = 531 and there is no decimation).
2. The `.ndj` preamble: how many rows, and the exact "software version / serial"
   line format (needed for `Determine ND-1000 software version` compatibility).
3. Exact numeric formatting per column (decimal places, padding, locale) for
   byte-identical round-trip.
4. Full metadata-column order for every non-Nucleic-Acid module (only Nucleic
   Acid was recoverable verbatim from the binary).
5. Whether `.ndv` vs `.ndj` differ only by preamble or also by column set.
6. The `.ndf` report-template and `.log` preferences binary layouts (only if we
   need to read/write those, which is optional for data compatibility).
