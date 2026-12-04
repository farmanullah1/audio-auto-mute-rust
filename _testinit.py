from pathlib import Path
p = Path("src/audio/callbacks.rs")
s = p.read_text()
old = """                volume_reduced: false,
                state_changed_at: Some(Instant::now()),"""
new = """                volume_reduced: false,
                capped_volume: None,
                state_changed_at: Some(Instant::now()),"""
cnt = s.count(old)
print("occurrences in callbacks.rs:", cnt)
# Only patch in the test module (callbacks.rs). The real init is in mute.rs (already patched).
assert cnt == 3, f"expected 3 test initializers, found {cnt}"
p.write_text(s.replace(old, new))
print("patched 3 test initializers")
