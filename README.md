# eulogy 🕯️

**Every line of code deserves a goodbye.**

`eulogy` writes a heartfelt obituary for any source file — dead or alive — by
reading its git history. Built for that bittersweet moment when you finally
`git rm` the 2,400-line `utils.js` that has been quietly doing 70% of the work
for six years.

You will not find peace. But you will find closure. Probably.

```
$ eulogy src/legacy/user_controller.rb

  ╔════════════════════════════════════════════════╗
  ║                IN LOVING MEMORY                ║
  ║                                                ║
  ║              user_controller.rb                ║
  ║         March 14, 2019 — April 26, 2026        ║
  ╚════════════════════════════════════════════════╝

  Born in a Rails sprint and raised through 47 contributors,
  user_controller.rb served 4.2M requests with quiet dignity.
  It survived the Great Refactor of 2021, the Rails 6 migration,
  and three product pivots.

  In its final months, it suffered from bloat-induced complexity.
  Its `create` method, once a slim 12 lines, had grown to 340.

  May it rest in /dev/null.
```

## Why does this exist

Because every refactor leaves casualties. Because nobody clapped when
`legacy_payment_processor.go` was deleted, even though it carried us through
Series A. Because `// TODO: refactor this someday` was not a TODO. It was
a vow.

Also because LinkedIn rewards you for posting feelings about code, and we
might as well lean in.

## Install

```bash
git clone https://github.com/yourname/eulogy
cd eulogy
cargo build --release
cp target/release/eulogy ~/.local/bin/
```

(Cargo will download 200 crates to compile a CLI that says nice things about
your dead Ruby files. This is fine. This is who we are now.)

## Usage

```bash
# The basics — works on any file you can name, even after `git rm`
eulogy path/to/file.rb
```

`eulogy` reads the file's git history (birth, contributors, commits, renames,
unresolved TODOs) and asks an LLM — or, in offline mode, a small army of
templated metaphors — to compose a fitting goodbye.

### Tones

```bash
eulogy --tone shakespeare        path/to/file.rb
eulogy --tone corporate          path/to/file.rb   # for the LinkedIn post
eulogy --tone gen-z              path/to/file.rb   # 💅✨💀
eulogy --tone french-philosopher path/to/file.rb   # for the LinkedIn post about the LinkedIn post
eulogy --tone gangster           path/to/file.rb   # they pushed first, kid
```

The default tone is `default`, which is to say "gentle, slightly melancholic,
with the dry humor of a junior dev who has just been added to the on-call
rotation."

### Formats

```bash
eulogy --format terminal  file.rb   # default. ASCII tombstone in your shell.
eulogy --format linkedin  file.rb   # ready to paste. Hashtags included. You're welcome.
eulogy --format markdown  file.rb   # for your blog, or your manager's eyes only.
```

### MEMORIAL.md

```bash
eulogy --commit path/to/file.rb
```

Appends the eulogy to `MEMORIAL.md` at the root of your repo. Over time this
file becomes a beautiful, slowly-growing monument to your team's bad
decisions and the brave files that paid the price for them. Print it bound
in leather as a Christmas gift for your CTO.

### Offline mode

```bash
eulogy --no-llm path/to/file.rb
```

For when you want to mourn quietly, on a plane, with no internet and a sense
of finality. Uses templates. Less poetic, equally final.

## LLM

`eulogy` speaks fluent Anthropic, OpenAI, Gemini, Mistral, and Ollama. Set
the API key for whichever you have a soul-bound contract with:

```bash
export ANTHROPIC_API_KEY=sk-ant-...      # claude-haiku-4-5 by default
export OPENAI_API_KEY=sk-...             # gpt-4o-mini
export GEMINI_API_KEY=...                # gemini-2.5-flash  (also: GOOGLE_API_KEY)
export MISTRAL_API_KEY=...               # mistral-small-latest
export OLLAMA_HOST=http://localhost:11434  # llama3.2 — local, free, slightly drunk
```

If multiple keys are set, `eulogy` picks the first available in this order:
**Anthropic → OpenAI → Gemini → Mistral → Ollama**. To force one, use
`--provider`:

```bash
eulogy --provider gemini   path/to/file.rb
eulogy --provider ollama   --model mistral path/to/file.rb
eulogy --provider openai   --model gpt-4o  path/to/file.rb
```

Override the model anywhere with `--model` or `EULOGY_MODEL`. The defaults
are tuned to be cheap and tender — not the moment to summon GPT-4 Turbo for
a 200-token poem about your dead Ruby file.

If no provider is configured, `eulogy` quietly falls back to offline
templates. It will not lecture you about it. It is not that kind of tool.

## Privacy

`eulogy` never sends your source code to the LLM. Only metadata leaves your
machine: the filename, the language, the line count, the dates, the
contributor names, and the text of any unresolved TODO comments — which,
let's be honest, are now part of the historical record anyway.

If even that is too much, use `--no-llm`. Your secrets die with the file.
Which is poetic, when you think about it.

## FAQ

**Is this serious?**
The code is. The output is.

**Will this work on `node_modules`?**
Please. Please do not.

**Can I use this in CI?**
You absolutely can pipe `eulogy` into a Slack webhook on every `git rm` in
`main`. We do not condone this. We do not condemn it.

**What if the file is still alive?**
Then this becomes a roast disguised as a eulogy. The file deserves to know
how you really feel.

**Can I add my own tone?**
Open a PR. We accept all tones except "neutral". Neutral is not a tone, it
is an absence of tone, and this project does not believe in absences.

**Why Rust?**
Because the file deserved a fast goodbye.

## Roadmap

- [ ] `--year 2026` — annual rétrospective ("This year, your repo lost 47 files")
- [ ] More tones: `haiku`, `noir-detective`, `irish-wake`, `tech-lead-on-too-much-coffee`
- [ ] Group eulogies for `git rm -r ./old-module/`
- [ ] Optional ASCII portrait of the deceased generated from its bytes
- [ ] A web service at `eulogy.dev` with a public hall of fame (opt-in only, we're not monsters)

## License

MIT. Use it freely. Bury your code with dignity.

---

*In memory of every `helper.js` that became 4,000 lines because nobody
wanted to argue about where to put things.*
