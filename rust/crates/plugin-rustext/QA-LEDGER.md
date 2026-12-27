# QA Ledger — plugin rustext

Clean-room: ditulis dari `pawn/rustext.inc` (6 native, enum
RussifierType -1..9) + README ziggi/rustext (MIT, v2.0.11).
Source C++ tidak dibaca.

Verifikasi: `cargo test -p plugin-rustext --offline` (konversi
CP1251, state default/pemain). Belum lewat host/Pawn asli.

## Native (6/6)

GetRussifierVersion ("2.0.11"), GetRussifierText,
SetPlayerRussifierType, GetPlayerRussifierType,
SetDefaultRussifierType, GetDefaultRussifierType (default
SanLtd persis README). Forward: tidak ada (update-checker
stock di .inc ikut ter-copy).

## BELUM TERBUKTI / batas ABI

- Hook paket RakNet GameText/TextDraw/Menu (fungsi inti asli):
  ABI Fase 8 tidak punya permukaan hook paket/teks → konversi
  otomatis per pemain BELUM; GetRussifierText eksplisit jalan.
- Tabel konversi persis tiap tipe russifier tidak
  terdokumentasi publik di .inc/README; semua tipe memakai peta
  slot CP1251 yang sama (А=0xC0..я=0xFF, Ё/ё, Ukraina) —
  perbedaan antar-tipe BELUM TERBUKTI.
