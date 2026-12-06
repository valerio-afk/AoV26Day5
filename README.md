# ⭐ Introduzione

Questo repository contiene la soluzione in **Rust** del problema [Day 5 – Rhythmic Factory](https://adventofcode.com/2026/day/5) di [Advent of Code 2026](https://adventofcode.com/2026).

Il problema consiste nel determinare tutti i valori raggiungibili attraverso una sequenza di operazioni eseguite su un display, utilizzando una serie di pulsanti con comportamenti particolari.

La soluzione affronta entrambe le parti del problema utilizzando due approcci algoritmici:

- **Parte 1:** ricerca ricorsiva in profondità (Depth First Search) con backtracking e pruning, per esplorare le combinazioni di pulsanti fino a un massimo di tre pressioni.
- **Parte 2:** esplorazione di un grafo di stati mediante Depth First Search, evitando di visitare più volte lo stesso stato.

Il progetto include inoltre un lexer implementato utilizzando la libreria [Logos](https://logos.maciej.codes/), per convertire la sequenza di pulsanti in una rappresentazione basata su token.

Il codice presente in questo repository è stato scritto durante le riprese del video CA-26-015 del canale YouTube [AFK](https://www.youtube.com/@valerio_afk).

# 📹 Video Utili

* [Video dove spiego un algoritmo ricorsivo simile a quello usato per la soluzione della prima parte del problema](https://youtu.be/4l2IP8s3E8Q)

* [Impariamo Rust in 1 ora](https://youtu.be/0h5IYbbU5iQ)

# 🏁 Quick start

Per compilare ed eseguire il progetto è necessario avere installato [Rust](https://www.rust-lang.org/tools/install) e Cargo.

Una volta clonato questo repository, puoi compilare ed eseguire il programma con il seguente comando:

```bash
$ cargo run --release
```

Il programma utilizza la sequenza di pulsanti definita nel codice sorgente come input.

Per utilizzare un input differente, modifica la stringa passata a `Token::lexer()` nel file `main.rs`.

Al termine dell'esecuzione verranno mostrati i risultati di entrambe le parti del problema:

- **Solution 1:** somma di tutti i valori distinti raggiungibili con al massimo tre pressioni.
- **Solution 2:** somma di tutti i valori distinti raggiungibili rispettando il limite di quattro cifre del display.

## ❤️ Dipendenze

Il progetto utilizza le seguenti librerie:

- [Logos](https://crates.io/crates/logos): lexer generator per la tokenizzazione dei pulsanti.

Le dipendenze sono gestite automaticamente da Cargo attraverso il file `Cargo.toml`.

# ✉️ Contatti

Lasciare un commento al video è un ottimo modo per porre domande generiche o condividere approcci alternativi alla soluzione del problema.

Domande specifiche sono incoraggiate via e-mail, presente nella sezione `Informazioni` sul canale.

# ⚖️ Licence Agreement

The code in this repository is released under the terms of [GNU GPLv3 Licence Agreement](https://www.gnu.org/licenses/gpl-3.0.html). A summary of this (and other FOSS licences is provided [here](https://en.wikipedia.org/wiki/Comparison_of_free_and_open-source_software_licenses)).

# ⚠️ Disclaimer

The code provided in this repository is provided AS IS and is intended for educational purposes only.

From the MIT License:

```text
THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

![GPLv3](https://img.shields.io/badge/license-GPLv3-brightgreen)

[![Instagram Profile](https://img.shields.io/badge/Instagram-%40valerio__afk-ff69b4)](https://www.instagram.com/valerio_afk/) [![YouTube Channel](https://img.shields.io/badge/YouTube-%40valerio__afk-red)](https://www.youtube.it/@valerio_afk)