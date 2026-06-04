These are the factual information about the decision to fork, with no drama, no accusation, just the simple facts. Here's the history:
  I discovered usagi 1.0.0 was released by watching a YouTube video from Gamerfromscratch
  (https://www.youtube.com/watch?v=yGW1M1LbnLc&t=449s&pp=ygUFdXNhZ2k%3D). I browsed the docs and was immediately charmed by the great feature set. Being an
  audiophile, I checked how sound/music was managed and discovered it was just file based. I saw a post on the Discord server about the possibility of adding
  code based sound generation and found out an issue on the GitHub repo about this. I proposed to tackle the endeavour and started working on a tentative PR.


These are my replies to the issue #297:

Reply 1:

---
yes, this! 
To keep things in check, maybe restrict the number of channels playing at the same time, 4 is a good start but 8 would be great, unless you allow paraphonic synthesis (multiple notes with the same oscillator parameters).

Also, some simple per channel effects would be nice:

- [ ] LP filter with cutoff and resonance knobs
- [ ] Delay
- [ ] Chorus
- [ ] Reverb

Happy to help sketching something. I can educate myself to the wonderful Rust!

---

I got no answer from the maintainer, but discovered later they were not available for a couple of days.

I admit I was a bit too eager, but I was able to draft the feature and posted a new reply to the issue:

---
**Disclaimer**: I am a heavy user of AI-assisted coding but I am also a seasoned developer which knows how to use it smartly. I always check the code results and make changes accordingly. I use a battle-tested "engineer first" approach which has worked well on many game dev projects. This is also my first contribution made with AI-pair programming. The following text is written by hand, cherry-picking pieces of code and comments by the Agent.

It's not yet ready for a PR, but I just finished exploring this with some prototypes and it looks very promising, but that's not really a surprise with raylib and Rust.

I have started with the shape proposed by @eglavas, i.e. a fire-and-forget `sfx.oscillator` rendering tones to in-memory WAVs played with raylib `Sound`. This works by building and caching a sound with `sfx.synth(opts)` which returns a `"synth:<params>"` string which can be used by `sfx.play`. A thin wrapper could of course do this in one step `sfx.oscillator(...)`. This works really well but doesn't add much in terms of sound palette vs external authored sounds. It works for small blips and blops.

I then followed a separate path with a looping based system fed into raylib `AudioStream` from the game loop each frame. The Lua shape is `sfx.synth_loop(handle, volume, pitch, pan)` to start playing a sustained seamless synthesized tone and `sfx.synth_stop(handle)` to stop the loop. A simple attack/release envelope is hardcoded to avoid clicking during start/stop and pitch changes. This also works well in parallel with the first path in terms of versatility for sustained sounds, but adds a separate annoying path and Lua function... 

... The next logical step was to try unifying oneshot and sustained/looping sounds. I tried using `AudioStream` and a separate envelope engine (ADSR, or other envelopes). This would in theory allow shaping the envelope for one shot sounds and also for pads/chords/drones/effects. In practical terms and after doing some tests on quality/latency this is not a viable solution with the capped 60 fps.

The final, more ambitious, path is not yet wired into the engine but the raw Rust prototype I made has revealed the true solution, which is the same way Pico-8/Picotron sound works: an audio-thread callback synth using raylib `AttachAudioMixedProcessor` (a callback invoked on the audio thread over the master mix). A synthesized blip in the callback and triggered from the game loop was as snappy as `Sound::play` , click-free and above all unaffected by a 60ms main-thread stall.

Before going on to the final wiring process of the prototype findings I'd like to make another prototype to validate the callback mixer approach on emscripten wasm/Web-Audio backend for web builds. Web-Audio is very capable, I have no doubts on this, but the implementation is very different.

---

I then posted two small videos showing the Lua examples using the features


I finally got a reply two days later:

---
@adamico I appreciate your enthusiasm and willingness to jump in with a PR, but a few things:

1. The CONTRIBUTING.md clearly states to discuss things first before jumping in - https://github.com/brettchalupa/usagi/blob/0b8c5f0d9c848bacd022fddb768fcb93b4fc9d38/CONTRIBUTING.md?plain=1#L3 - I haven't had a chance to even respond or weigh in on my thoughts/API shape/etc.
2. I really don't want PRs that are generated from AI agents. It's fine if people use it to help learn or try something on their own, but what has happened now multiple times is that a PR gets made that's quite large and verbose and contains features or code that I wouldn't necessarily want (because we didn't discuss it yet).
3. Did you test your PR on WASM, Windows, and Linux? It looks like from the window chrome you're on macOS, but all features must work the same across all operating systems. WASM in particular is very important that it works.
---

My reply:

---
1. I should have read the contributing document and discussed it with you beforehand, sorry about jumping on the PR right away.
2. About AI PRs, I understand your point and that's the reason I posted the disclaimer. I've been using AI as a pair programming/grunt work in game dev for a while now and with many different engines/frameworks, but this is my first AI assisted PR. I've tried curating the contents, but I need to improve the process. I'm also aware about the problem of AI slop generated PR on OSS (Godot is the main source of this), but I'd like to know if it's a definite no, or if you're open to have less verbose code and comments. If it's a no, I'll understand and keep it to lua tools only.
3. I tested the feature on a WASM ~~prototype but not in the final code~~ build and it works perfectly. It also works perfectly on macos. Not tested on Win and Linux, but I can test on these platforms.

Let me know if I can go on with this.
---

While waiting for an answer, I also DMed the maintainer on Discord to have an informal chat about the PR, explaining my overeagerness was partly caused by a medical condition. They replied a couple of days later with a very positive attitude (I'm not quoting directly because of privacy reasons) and encouragements to pursue the PR work.

I then proceeded to polish the code, remove the unnecessarily verbose code comments, add some more tests and finally submit the PR for review.

The PR was merged and the feature was to be added in the next release.

This is the comment by the maintainer on the merged PR:

---
The new synth functionality will ship in v1.1.0, as @adamico's PR has been merged. 🚢 The API ended up resulting in a new `synth` namespace, so `synth.sfx(opts)` and `synth.music(opts)` exist to allow playing sfx or music accordingly with the synthesized sounds. 
---

Less than 24 hours later the commits were reverted:

---
revert: "feat(synth): ability to play synthesized music and sfx (#307)"
This reverts commit ebf583e.

The PR was made by an AI agent, which goes against the new policy for the
project I have decided.
---

Unfortunately the PR had been completely deleted before the repo was moved from GitHub to Codeberg (probably after the PR feature got disabled), so I cannot quote the PR discussion or review comments.

I discovered the revert on the Discord server but I never got contacted by the maintainer.

A new issue was opened by the maintainer after the PR was reverted:

---
Add a new tool tab when launching `usagi tools` that uses the same audio engine from the new `synth` namespace added in https://github.com/brettchalupa/usagi/pull/307/ (from https://github.com/brettchalupa/usagi/issues/297) to generate sound effects. There should be various knobs/sliders like https://pro.sfxr.me/ and the older bsfxr. The export is copying the Lua synth code to clipboard or downloading a .wav file that can be used.

Additionally, it'd be nice to be able to paste in Lua synth code to make it easy to export to .wav. That way if someone wants to move engines or do something else with them, there's a common format that can be exported.

This will make generating sound effects with the engine must faster to do and not require an external tool.
---

I then decided to leave the fork network, make my fork private, temporarily rename the fork and dereference the original repo.
