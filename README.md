<p align="center">
  <img src="docs/img/cover/cover.png" alt="Librarian cover: Graph Engine tests without explaining, Evidence Builder organizes and selects, agents interpret outside the core" width="100%">
</p>
<h1 align="center">Librarian</h1>
 
<p align="center">
  <em>Condensing the facts from vapors of nuances.</em>
</p>
<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-111111?style=flat-square" alt="License: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/rust-stable-111111?style=flat-square" alt="Rust">
  <img src="https://img.shields.io/badge/analyzes-Rust%20%C2%B7%20Python-111111?style=flat-square" alt="Analyzes Rust and Python">
  <img src="https://img.shields.io/badge/status-restructuring-111111?style=flat-square" alt="Status: restructuring">
</p>
<p align="center">
  <strong>English</strong> · <a href="README.pt-BR.md">Português</a>
</p>

---
 
## Inspiration

Librarian is an **evidence librarian for code**, inspired by the Librarian in Neal Stephenson's *Snow Crash*. In the novel, he is a program that finds and organizes what is written about ancient religions, myths and languages, and he is the one Hiro turns to in his investigation. He delivers the facts (here, what is written in the code) and reports what other researchers have already concluded (the holdings, approved by a person).

Some stories change with the people who tell them. The goddess Asherah runs through Sumerian, Babylonian and Hebrew myths, and not always under the same name: different paths that cross. The Librarian shows those paths (here, ambiguity: the dashed line).

But when Hiro wants to know why Sumerian disappeared, he tells what is known, that its people were conquered, and stops there (here, the gap). Being just a program, he would be *"on very thin ice to speculate"*. The one who connects the dots and concludes is Hiro.

That is Librarian's philosophy: deliver everything that is written, and stop where the ice gets thin. The project is the library, and what is written in it, the code, is the source of truth. Each file is a book, each class (in Rust, the type with its `impl`) is a chapter, each function or method is a passage, and each call is a reference from one passage to another. What explains a passage may be one reference away or twenty, and being close is not the same as mattering. The graph is the map of those references.

Agents play the part of Hiro: they ask, interpret and conclude. The librarian finds the starting passage, follows the references, groups what it found and hands it over with honest labels:

- **full line:** "this reference is certain", because the code says so (a written type, an import, the scope);
- **dashed line:** "it could be this passage or that one". It shows the candidates side by side and does not choose for you;
- **gap:** "I don't know this one". From there on it is thin ice: it says so and stops, instead of guessing;
- **out of the project:** "the reference is certain, but it continues in another library", and it stops there.

When a passage is cited by the name of a chapter that only inherited it, the librarian checks which chapter it was actually written in. A book it could not read shows up as sealed, never as blank. And the holdings are the notes of those who researched before, checked by people: what is learned in one question is kept for the next ones.

It does not interpret the content, measure, execute, propose changes, or talk to language models. That is the agents' job. What it guarantees is that everything it delivers points to real bytes of the project. It is built to declare what was left out; the known limits are listed [below](#known-limitations).
 
The line at the top adapts one from the same novel.
 
> **Under restructuring (since 2026-11-30).** This README describes the Librarian the project is heading towards. Some parts already exist, others are being built step by step, and what changes in each step is listed under [Restructuring status](#restructuring-status). Earlier versions, with model sending, measurement and the Ladder, are in the [history](docs/historico/).
 
## Objective

Build a deterministic evidence layer for code analysis, in which every link is traceable to its origin in the project and receives an explicit certainty classification. Librarian reduces false conclusions by separating observed relationships, ambiguous candidates, gaps and limits of the analysis. Agents can interpret this evidence, but hypotheses are not promoted to facts without human verification.

> **Reliability = traceable evidence + deterministic rules + explicit uncertainty classification + human validation + declared limits.**

## The problem
 
An agent analyzing a project usually gets too much context, or picks on its own what to read. Either way, the answer may sound right with no way to tell where it came from, and the worst error is not missing information: it is the **false path**, a link stated with certainty that does not exist. It is stepping on thin ice without telling anyone.
 
Librarian separates two things: **what the code states** and **what someone interprets**. The first is mechanical and checkable, and stays with Librarian. The second stays with agents and people.
 
## How it works
 
```mermaid
flowchart LR
    Q[Agent question] --> N[Entry nodes]
    N --> P[Traversal over the links]
    P --> E[Delivery by contract]
    E --> A[Agent interprets]
    A -->|gap| C{More evidence?}
    C -->|up to 3 requests| P
    C -->|no answer| H[A person decides]
    H --> F[Fact holdings]
    F -.reused.-> E
```

_This is the full flow. Today Librarian already builds and checks the links; storing, traversing and delivering them are steps 6 and 7._
 
1. **The question** arrives in natural language, and Librarian finds the entry node or nodes in the graph. *Today entry nodes are given by hand; lexicon search comes back after the restructuring.*
2. **The traversal** follows references like a compiler: it follows full lines, follows dashed lines a person confirmed, and **stops** at unconfirmed dashed lines, at gaps and at depth limits. Every stop is declared.
3. **The delivery**, as requested: the cards without facts, the cards with person-validated facts, or the whole path. Always with **seals** (what holds for the whole evidence), **gaps** (what is not known) and **what was left out**.
4. **The gap cycle:** the agent may ask for more evidence up to 3 times. With no answer, a person decides, and the fact goes into the holdings, where it is reused in later questions.

### Reviews come only from people
 
A dashed line becomes a followed path when a person gives it a **review**: "checked, it is this one". The review lives in a separate, append-only log that never erases what the rule said. If the code changes, the review goes back to "to review". The agent proposes; the person validates.
 
### Honest labels along the way
 
Each link in the delivery says what the traversal did with it, like the note the librarian leaves beside each reference:
 
| Situation | Label (`traversal`) |
|---|---|
| Certain link inside the project, or dashed link with a review | `followed`: "I went there, here it is" |
| Dashed link without a review | `not_followed`: "there is more than one reading; someone has to check" |
| Certain link out of the project (e.g. a library) | `out_of_project`: "it continues in another library" |
| Gap | `gap`: "from here on it is thin ice" |
| The traversal hit the limit | `cut`: "I stopped here; there are more references ahead" |
 
Each link also states **what kind of relation** it is (`call`, `field_read`, `field_write`, `control_dependence`). The kinds Librarian does not compute yet are declared in every delivery, so that silence does not read as "does not exist".
 
The whole format is in the [delivery contract v0](docs/plano/contrato/delivery-v0.schema.json), with [examples](docs/plano/contrato/exemplos/).
 
### What works today

#### How a call becomes a link

```mermaid
flowchart LR
  A["Project code<br/>Rust and Python"] --> B["Readers<br/>syn and Ruff's Python parser"]
  B --> C["Immutable edition<br/>with hashes"]
  C --> D["Symbol graph<br/>functions, methods, classes"]
  D --> E{"Each call:<br/>what is the target?"}
  E -->|"the type says"| F["Full line"]
  E -->|"the type says, and it is<br/>in a library"| G["Full line<br/>out of the project"]
  E -->|"could be A or B"| H["Dashed line<br/>with the candidates"]
  E -->|"cannot tell"| I["Gap with the reason<br/>no candidate, above the limit,<br/>dynamic access, macro"]
  B -.->|"file it could not read"| K["File declared<br/>as not read"]
```

#### How a link is checked

```mermaid
flowchart LR
  A["Sample checked by a person<br/>in the source code"] --> B["The precision gate runs<br/>Librarian on 3 projects"]
  B --> C["Each call gets a category<br/>correct, ambiguous, no candidate..."]
  C --> D{"Worse, or changed<br/>outside the forecast?"}
  D -->|"no"| E["Passed"]
  D -->|"yes"| F["Failed:<br/>back to the code"]
  E -.->|"if it changed, a person approves"| H["New baseline"]
  C -.->|"false link"| J["Does not enter the baseline<br/>without a decision"]
```

_Approving the baseline is a working rule of the project: the program does not enforce it._

## What Librarian does not do
 
| Does not | Who does |
|---|---|
| Interpret the code or explain what it means | Agents |
| Measure performance, run the project, propose changes | Agents (impact, performance, experiments) |
| Talk to a language model | Agents |
| Turn a hypothesis into a fact | A person |
| Generate text on the fly | Nobody: notices and refusals have a fixed code, from a single catalog |
 
## Traceability
 
- **Sources:** the *edition* stores the bytes of every file, with SHA-256, and verification redoes the extraction without depending on the original project. A hash proves consistency, not authenticity.
- **Links:** each link points to the file, lines and bytes that authorized it, and to where the certainty came from (the written type, the import, the scope).
- **Reviews:** people only, in an append-only log, kept apart from the rule's verdict.
- **Facts:** keep their full origin and are rechecked on every edition: **current**, **stale** or **revoked**. Current means the cited text is unchanged, not that its meaning was reviewed.
- **Requests:** every delivery request is recorded with its hash.

Every rule change goes through a **precision gate**: links are compared against a hand-validated truth (samples from Healthchecks and the Polar server, in Python, and from a ray tracer, in Rust). A step is only accepted if the gate approves.

**Measured so far (2026-12-15):** no false full line in the validated samples of the three projects (201 calls in Polar). This holds for those samples, not for every call or every project.
 
## Components
 
| Crate | Role |
|---|---|
| [`librarian-ingest`](crates/librarian-ingest/README.md) | The edition, the extractors (Rust and Python), the links, the traversal and the inventory |
| [`librarian-graph-engine`](crates/librarian-graph-engine/WORKFLOW-V0.1.md) | Dossiers and the check of the prepared query |
| `librarian-core` | Shared contracts |
| [`librarian-evidence`](crates/librarian-evidence/README.md) | The Evidence Builder: builds, checks and remakes the evidence package of each question and the envelope suggestion, from the data it is given only; it reads no file and calls neither Git nor a model |
| [`librarian-llm-engine`](crates/librarian-llm-engine/README.md) | The claims contract and the mechanical check of citations. Model sending left in step 1 |
| [`librarian-studio`](crates/librarian-studio/README.md) | The local server and the page: the desk where a person browses the graph, follows the calls and prepares questions (reviews arrive in step 6) |
 
## Restructuring status
 
One of the librarian's bad habits at a time, with the precision gate at the end of each step:
 
| Step | What changes | In the analogy | Status |
|---|---|---|---|
| 0 | The precision ruler | Set aside texts already checked by hand, to judge the catalog by them | done |
| 1 | What is not the librarian's job leaves: measurement, the Ladder, the Ruler, model sending, prose, skills, the 3D city | Give back to Hiro what is Hiro's job | done |
| 2 | English and a single catalog of notices | Standard labels | done |
| 3 | Stable identity for every symbol | A permanent call number | done |
| 4 | "Only one with that name" stops counting as certainty | Stop guessing by the title | done |
| 4b | A type written in the code becomes a full line | Read the label on the spine | done |
| 5a | Recorded formats with no text for the model; unread files declared; agent-approved facts marked | Honest labels on every delivery | done |
| 5b | What it does not see, declared on the routes: macros, dynamic access, why a call has no link, the node limit; seals on every node and link | Say which pages were left out | done |
| 5c | The answer by contract | Check the form that comes back | done |
| 5d | Harden certainty: the five questions left open | Recheck the doubtful labels before inking them | done |
| 5e | A third test project: the Polar server (Python, FastAPI) | Try the catalog on a third library before inking it | done |
| 5f | The Polar's truth: a validated sample enters the precision gate | Have the librarian check the third library's labels | done |
| 5f2 | The new Python reader (Ruff's parser), with the old one kept for older profiles; no new rule | Learn to read the newer script | done |
| 5g | Service singletons: the type of a module variable built once from a project class | Read the name written in the text before guessing by the title | done |
| 5h | `TYPE_CHECKING` names and `@overload`: the target is what runs, never a name that only exists for the type checker or a stub without a body | Read the book, not the blurb on the back cover | done |
| 5i | The `Self` a class method returns: `X.from_session(session)` gives an `X` or a subclass, not the class that writes the method. Before it, possible false full lines are fixed | Whoever is born into a family takes its name, not the scribe's | done |
| 5j | The whole Python measured, with no new rule: the full lines of the Polar and of Healthchecks compared with a type checker, and a sample of those it cannot judge checked by a person | Take stock of the whole library before inking the catalog | planned |
| 5k | A second, large Rust project, ripgrep: measured and fixed | Try the catalog on a fourth library, in another language | planned |
| 5l | The truth of ripgrep: a sample validated by a person, and the fourth project at the precision gate | Have the librarian check the fourth library's labels | planned |
| 6 | Links and reviews stored | The catalog in ink, the stamp in a separate book | planned |
| 7 | Traversal and delivery by contract | Hand over the package on the form | planned |
| 8 | A simple page to search and give reviews | The reference desk | planned |
 
**After step 8:** the Python extractor rewritten on the new reader, with field reads and writes separated; relevance slicing; the Django profile (route → view); search and lexicon back; and the agents.
 
The full plan, the decisions and the report of each step are in [`docs/plano/`](docs/plano/) and [`docs/reports/`](docs/reports/) (in Portuguese).
 
## Install and run
 
**Requirements:** [Rust](https://www.rust-lang.org/tools/install) stable. The first time the Path view opens, a connection to download ELK from jsDelivr (until step 8); nothing else on the page is downloaded.
 
```sh
git clone https://github.com/ViniciusSJV/librarian.git
cd librarian
cargo run --release --locked -p librarian-studio
```
 
Open <http://127.0.0.1:8765/>. For another port, add `-- --port 9000`. On Windows, double-clicking `STUDIO.cmd` builds, starts the server and opens the browser.
 
**Where the data lives:** in `.studio/`, at the Librarian root, outside Git. Librarian only writes to the analyzed project when you ask it to.
 
**From the command line:**
 
```sh
echo '{"project":"my-project","inputs":["src"]}' > sources.json
 
cargo run --locked -p librarian-ingest --bin librarian_ingest -- generate ../my-project sources.json ./edition
cargo run --locked -p librarian-ingest --bin librarian_ingest -- verify ./edition
cargo run --locked -p librarian-ingest --bin librarian_ingest -- graph ./edition ./graph.json v2
cargo run --locked -p librarian-ingest --bin librarian_ingest -- investigate inventory ./edition
```
 
## Known limitations
 
- **Only what is written.** Librarian reads names and types written in the code and does not infer types. Homonyms stay as candidates (dashed). Calls inside macros are not seen; since step 5b the routes declare each macro that may hide one.
- **Field relations are not computed** (reads and writes), in either language, and in Python today's extractor does not tell a field write from a field read. The delivery declares this.
- **Control dependence** ("B only runs if a condition in A allows it") is not computed.
- **Python syntax the reader does not take.** Since step 5f2 (profile v12) the Python reader is Ruff's parser, which reads the 40 files of the Polar server the old reader could not (`except A, B:` from 3.14, and one f-string). A file with a t-string or with a default on a type parameter is still refused whole, with the diagnostic `python_construct_not_supported` (none in the three test projects). A file that is not read has none of its functions or calls in the graph, and a call to a function in it comes out as a gap that says there is no candidate in the project, and, since step 5g, the gap says the file was not read (except when the function arrives through an `__init__.py` that re-exports it). Editions from profiles v1 to v11 keep the old reader.
- **Rust workspaces with several crates:** a `use other_crate::…` comes out as a full line out of the project even when that crate is analyzed too. This is a known false full line (48 in Librarian's own workspace, none in the ray tracer), to be fixed in the step of the second Rust project.
- **Absence in a view does not prove nobody uses it.** Librarian says what it saw and what it could not see.
- **The 26 facts from the Healthchecks pilot** were approved by an agent's review, not by a person. Since step 5a they carry the seal `FACTS_APPROVED_BY_AGENT`; no fact shows as reviewed by a person until there is a field for who reviewed it.
- **Platform.** Real use is recorded only on Windows. CI runs `cargo test` on Ubuntu and Windows; the page's screen batteries stay out of it and depend on local data.

## Technologies
 
Rust workspace, no database. Extraction with `syn` (Rust) and, for Python, Ruff's `ruff_python_parser` since profile v12 (`rustpython-parser` stays for profiles v1 to v11 and for annotations written as text), behind an extractor boundary with versioned profiles; older editions remain verifiable. The server is minimal HTTP over `std`, and the page is a single `index.html`. No embeddings, no vector search.
 
## Documentation
 
Mostly in Portuguese: [Vision and method](docs/plano/visao-e-metodo.md) · [Current state](docs/plano/00-estado.md) · [Plan](docs/plano/PLANO.md) · [Decisions](docs/plano/decisoes.md) · [Delivery contract v0](docs/plano/contrato/delivery-v0.schema.json) · [Python pilot 1 (Healthchecks)](docs/reports/PILOTO-1-HEALTHCHECKS.md) · [History](docs/historico/)
 
## License
 
[Apache License 2.0](LICENSE).
