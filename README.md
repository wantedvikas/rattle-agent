<p align="center"><img src="docs/logo.svg" width="96" alt="rattle-agent logo"></p>

<h1 align="center">rattle-agent</h1>

<p align="center">
  <a href="https://wantedvikas.github.io/rattle-agent/"><img src="https://img.shields.io/badge/live%20demo-open-3DDC97?style=flat-square" alt="Live demo"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT license"></a>
  <a href="https://github.com/anthropics/rattle"><img src="https://img.shields.io/badge/Rattle-research%20preview-orange?style=flat-square" alt="Rattle research preview"></a>
  <img src="https://img.shields.io/badge/runs%20in-GitHub%20Codespaces-24292f?style=flat-square&logo=github" alt="Runs in GitHub Codespaces">
  <img src="https://img.shields.io/badge/Claude%20Code-skill-D97757?style=flat-square" alt="Claude Code skill">
  <img src="https://img.shields.io/badge/Mac%20%7C%20Windows%20%7C%20Linux-client-555?style=flat-square" alt="Mac, Windows, Linux">
</p>

<p align="center"><a href="https://wantedvikas.github.io/rattle-agent/"><img src="docs/demo.gif" width="720" alt="Demo: switching i < len to i <= len makes Rattle refuse the build"></a></p>

<p align="center"><b><a href="https://wantedvikas.github.io/rattle-agent/">Try the live demo</a></b>: flip one character and watch the compiler refuse the bug.</p>

Run Anthropic's new verified language [Rattle](https://github.com/anthropics/rattle) from a Mac or Windows laptop, and let an AI coding agent (Claude Code, or any agent that reads skills) write the proofs.

Rattle proves a program correct down to the machine code. But it only runs on x86_64 Linux, and building its compiler takes hours on a big machine. This repo moves all of that into a free GitHub Codespace and gives your agent one command, `rcheck`, to check a crate from your own machine.

## What it looks like

An off-by-one bug (`<=` instead of `<`) in a search loop. No test, no crash: the compiler just refuses to build it.

```
$ scripts/rcheck demo/sift
    goal in_bounds-items, line 25 : loop-i.i < (length args.items.now)
ERROR: Build did NOT complete successfully
```

The agent reads the goal, sees it is false when `i` equals the length, fixes the loop, and runs it again:

```
$ scripts/rcheck demo/sift
INFO: Build completed successfully, 9 total actions
```

Full logs: [demo/broken.log](demo/broken.log), [demo/fixed.log](demo/fixed.log). Try it yourself: [demo/README.md](demo/README.md).

## Setup (once)

You need the [GitHub CLI](https://cli.github.com) (`gh`).

1. Allow codespaces for the CLI:

       gh auth refresh -h github.com -s codespace

2. Fork or use this repo as a template, then create a 4-core codespace (the free plan gives 120 core-hours a month):

       gh codespace create -R <you>/rattle-agent -m standardLinux32gb --idle-timeout 240m --retention-period 720h

3. Start the build inside it. It runs on its own; ours took 6 h 31 min on 4 cores / 16 GB, plus 16 min to check the library proofs:

       gh codespace ssh -c <name> -- 'cd /workspaces/rattle-agent && nohup bash scripts/setup.sh > ~/setup.log 2>&1 &'

   The codespace stops after 4 idle hours. Check on it now and then (`gh codespace ssh -c <name> -- tail -3 ~/setup.log`), which also keeps it awake. It is done when the log says `RATTLE READY`.

4. On your machine:

       export RATTLE_CODESPACE=<name>
       scripts/rcheck demo/sift

Stop the codespace when you're done (`gh codespace stop -c <name>`); the build stays in it.

## Run it locally (x86_64 Linux, no Codespace)

Rattle needs **x86_64 Linux**. That means a Linux PC, a Windows PC with **WSL2** (Ubuntu), or a cloud VM. An Apple Silicon Mac can't build it natively; use the Codespace above.

What you need (from Rattle's own docs): [rustup](https://rustup.rs), Bash 4.4+, GNU coreutils 8.31+, git and curl. Rattle asks for 12 cores and 32 GB of RAM; it also built for us on 4 cores and 16 GB, just slower. Keep about 20 GB of disk free.

1. Install the tools (Ubuntu / Debian / WSL2):

       sudo apt update && sudo apt install -y build-essential git curl
       curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
       source ~/.cargo/env

2. Get this repo and build Rattle (the same script the Codespace uses; it puts Rattle in `~/rattle` and Bazel in `~/bin`):

       git clone https://github.com/wantedvikas/rattle-agent.git && cd rattle-agent
       nohup bash scripts/setup.sh > ~/setup.log 2>&1 &
       tail -f ~/setup.log      # done when it prints RATTLE READY

3. Check a crate on the same machine:

       RATTLE_LOCAL=1 scripts/rcheck demo/sift

With an agent, tell it to use `RATTLE_LOCAL=1` instead of `RATTLE_CODESPACE`.

## Use it with an agent

Open this folder in Claude Code. The skill in `.claude/skills/rattle-agent` tells it to read Anthropic's own Rattle and AnTT skills from the codespace, to check every change with `rcheck`, and never to pass a proof by weakening a contract. Then ask, for example:

> Write a Rattle function that returns the largest item of a slice, with a contract, and prove it.

Other agents: point them at `.claude/skills/rattle-agent/SKILL.md`.

## Tests passed. Rattle said no.

Claude wrote 8 everyday functions (binary search, leap year, a money transfer with a fee, bill split...). Each one passes its normal tests in plain Rust. Rattle refused all 8, and each refusal was a real bug: 5 crash on some input, 3 give a wrong answer (2000 not a leap year, 1 rupee vanishing, a group overpaying a bill). All 8 fixed and proved.

<p align="center"><a href="https://wantedvikas.github.io/rattle-agent/duel.html"><img src="docs/duel.gif" width="720" alt="Tests passed, Rattle said no"></a></p>

[Watch all 8](https://wantedvikas.github.io/rattle-agent/duel.html) · tests, breaking inputs and raw logs in [duel/](duel/)

## Bonus: a graphics card, rendered by a verified ray tracer

Rattle ships a ray tracer whose math is proved against the rendering equation (the physics of light). Its scenes can only use two shapes, blocks and balls, so this GPU is thousands of them: bead-like fan blades, heatsink fins, gold contacts and lit rings.

<p align="center"><img src="docs/gpu-spin.gif" width="720" alt="The graphics card with its fans spinning, every frame rendered by Rattle's verified ray tracer"></p>

The spin is 45 frames, each one rendered by the proved ray tracer at 1920x1080 (about 24 seconds a frame, 18 minutes in all, on the 4-core codespace). The fans have 9 blades, so turning them by 40 degrees loops forever. A still frame took 24 seconds (the ray tracer itself builds in about 10 minutes, once). Fun detail: Rattle first refused the scene, because one color channel was 255 and the proved renderer only accepts up to 254.

To render it yourself, inside the codespace (or your Linux machine):

    cd ~/rattle/rattle/examples/ray_tracer/scenes/src
    cp /workspaces/rattle-agent/scenes/gpu.rs .   # or the path of your own clone
    sed -i 's/^mod desk;/mod desk;\nmod gpu;/; s/        "desk" => Some(desk::scene(width, height)),/&\n        "gpu" => Some(gpu::scene(width, height)),/' lib.rt
    cd ~/rattle/rattle
    ~/bin/bazel build //examples/ray_tracer/demo
    ./bazel-bin/examples/ray_tracer/demo/demo fast gpu 1920 1080 > gpu.ppm
    # spinning: GPU_SPIN=0 .. 1 turns the fans by one blade gap
    for i in $(seq 0 44); do GPU_SPIN=$(awk "BEGIN{print $i/45}") ./bazel-bin/examples/ray_tracer/demo/demo fast gpu 1920 1080 > f$(printf %02d $i).ppm; done
    ffmpeg -stream_loop 5 -framerate 30 -i f%02d.ppm -pix_fmt yuv420p spin.mp4

`gpu.ppm` opens in most image viewers, or convert it with `ffmpeg -i gpu.ppm gpu.png`. The scene code is [scenes/gpu.rs](scenes/gpu.rs).

## Honest limits

- Rattle is a research preview from Anthropic. It is not security audited and has known holes; don't use it for production. See its [threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md).
- 4 cores / 16 GB is below what Rattle asks for (12 cores / 32 GB). It worked for us, but a future version might not fit.
- Writing proofs is real work. Small crates take seconds per check, but a proof can take many rounds.
- This project is not made by or affiliated with Anthropic.

## License

MIT for this repo. `demo/sift` is adapted from Rattle's skill, and `scenes/gpu.rs` builds on Rattle's ray tracer scene tools; both are Apache-2.0.
