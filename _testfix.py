from pathlib import Path
p = Path("src/audio/callbacks.rs")
s = p.read_text()
old = """        let fake = FakeVol { scalar: std::cell::RefCell::new(0.5), muted: std::cell::RefCell::new(true) };"""
new = """        let fake = FakeVol { scalar: std::cell::RefCell::new(0.8), muted: std::cell::RefCell::new(false) };"""
assert old in s, "FakeVol construction not found"
p.write_text(s.replace(old, new))
print("test construction fixed")
