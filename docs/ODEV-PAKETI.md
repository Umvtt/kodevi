# Ödev paketi: proposal

Status: **being built** (round 3). The owner took the recommended answer
to the three questions at the end on 2026-12-16; how each was built is in
D-072.

## What it is for

A teacher gives the class one file. A student opens it in Kodevi, sees the
task, writes the program, presses Kontrol et as often as they like, and
gets one file back to hand in. The teacher opens the handed-in files and
sees which checks pass. No server, no accounts, no network: files move the
way they already do in class (USB stick, shared folder, school platform,
e-mail).

## The two files

### 1. The package the teacher hands out: `<ad>.kodevi-odev`

A ZIP file with:

| Inside | What |
|---|---|
| `odev.toml` | The same format as a built-in exercise (`docs/ALISTIRMA-YAZMA.md`): `baslik`, `gorev`, `baslangic`, `ipuclari`, `[[ornek]]`, `[[kontrol]]`, plus `bicim = 1` and an optional `son-tarih` shown to the student (not enforced). |
| `baslangic.py` | Optional start file, when it is longer than fits nicely in `baslangic`. |

Reusing the exercise format means one checker, one set of rules for
comparing output (`normalize`) and one writer's guide. A teacher can turn
any built-in exercise into a package with "Ödev paketi olarak kaydet".

### 2. The file the student hands back: `<ad>-teslim.kodevi-odev`

The same ZIP with two more entries:

| Inside | What |
|---|---|
| `cevap.py` | The student's program as it was when they pressed "Teslim dosyası oluştur". |
| `sonuc.toml` | What Kontrol et said at that moment: how many samples and checks passed, Kodevi's version, the date. Only a reminder: the teacher's Kodevi checks again. |

No name, class or number is written unless the student types them in the
"Teslim" form (same rule as the flowchart export header, D-044: the form is
never saved on the computer). The file name is chosen by the student in a
normal Save dialog.

## In the app

- **Student:** opening a `.kodevi-odev` (double-click, Dosya aç or drag)
  opens it like an exercise: the task in the Alıştırmalar panel, the code
  beside it. A new button "Teslim dosyası oluştur" saves the hand-in file.
  Progress stays on the computer like `alistirmalar-cozulen`.
- **Teacher:** "Teslimleri kontrol et" picks a folder of hand-in files and
  shows a table: file name, name typed (if any), samples passed, checks
  passed, and a button to open the code. Every check runs in the limited
  runner, one file at a time, only when the teacher presses the button.
  Nothing is run when a file is opened.

## Safety and cheating

- A hand-in file is student code. The teacher's Kodevi treats it like any
  other program: the same limited runner, the same İpucu for code that
  deletes files or runs programs, and never automatic.
- The checks inside a package can be read by anyone who unzips it. That is
  fine for practice; it does not stop a student from writing code that
  only prints the expected answers. Hiding checks properly needs a server
  or encryption with a key the student does not have; both are out of scope
  for a free, offline editor. The teacher's own Kodevi can add extra
  checks of its own when marking (an optional `ek-kontrol.toml` the teacher
  keeps and never hands out). Recommended: say this plainly in the
  teacher's guide instead of pretending it is safe.
- ZIP reading must limit size and entry count, and refuse paths with `..`
  or absolute paths. The `zip` crate would be a new dependency; a small
  reader for stored (uncompressed) entries, like the hand-written PDF
  writer, is possible but more code to get right. Owner decision.

## Cost

Large: file format and reader/writer (with tests for broken and hostile
files), the open flow, the hand-in form, the teacher's table, a guide for
teachers in Turkish, and Windows file association in the installer.
Roughly the size of Alıştırmalar again.

## Questions for the owner

1. **New dependency for ZIP?** Recommended: yes, the `zip` crate with only
   the "deflate" feature, after `cargo deny` checks its licence; the
   alternative is plain folders instead of one file, which teachers find
   harder to hand out.
2. **Teacher view in the same app?** Recommended: yes, behind a "Öğretmen"
   item in the command list (F1), not on the main screen, so students do
   not trip over it.
3. **Hidden checks?** Recommended: no real hiding (see above), only the
   teacher's optional extra checks.
