# Apollo 11 – simulátor letu

Simulátor mise Apollo 11 postavený na **původním kódu řídicího počítače** (AGC).
Cílem je let včetně interiéru velitelského a lunárního modulu ve 3D, volného pohybu
v kabině, výstupu na povrch Měsíce a návratu.

| Část | Stav |
|---|---|
| `agc/` – emulátor Apollo Guidance Computeru (Block II), vlastní implementace v Rustu | hotovo, ověřeno |
| `rom/Luminary099.bin` – původní software LM pro Apollo 11 (Luminary 099) | hotovo |
| `panel/` – věrohodný panel DSKY (kreslený softwarově, použitelný i jako 3D textura) | hotovo (náhled) |
| 3D kabina LM, fyzika sestupu, výstup na povrch | rozpracováno |
| Velitelský modul (Comanche), start, translunární let, návrat | plánováno |

![DSKY](docs/dsky-preview.png)

## Emulátor AGC

* Emuluje instrukční sadu, přerušení, časovače TIME1–TIME6, kanály I/O a DSKY.
* Spouští nezměněný **Luminary 099** přeložený assemblerem yaYUL z projektu
  [Virtual AGC](https://github.com/virtualagc/virtualagc) (volné dílo).
* Správnost se ověřuje porovnáním s referenčním yaAGC **instrukci po instrukci**
  (`tools/compare_trace.sh`) – shoda pro desítky milionů cyklů, tj. minut letu.
* Emulátor je psán od začátku; referenční yaAGC (GPL) se používá jen jako orákulum
  v testech a není součástí tohoto kódu.

```
cargo test -p agc --release                 # testy (start, V37E00E, hodiny V16N36E)
cargo run -p panel --release --example preview   # vykreslí /tmp/dsky.png
```

## Sestavení (GitHub Actions)

`.github/workflows/build.yml`:

1. **rom** – přeloží Luminary 099 z originálních zdrojů a porovná s `rom/Luminary099.bin`,
2. **agc** – testy + porovnání stopy registrů s referenčním emulátorem,
3. **windows** – sestaví aplikaci pro Windows a nahraje jako artefakt.

## Licence

MIT (viz `LICENSE`). Luminary 099 je volné dílo. Písmo Liberation (SIL OFL) je v `panel/assets`.

## 3D aplikace (`sim`)

Kabina lunárního modulu v první osobě s funkčním DSKY napojeným na emulovaný AGC (Luminary 099), otevíratelný poklop, žebřík a měsíční povrch.
Spuštění: `cargo run -p apollo11 --release`. Ovládání: WASD + myš, E (poklop/žebřík), klik myší nebo klávesnice na DSKY.

![Kabina LM](docs/kabina-lm.png)
![LM na povrchu](docs/lm-povrch.png)
