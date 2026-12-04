from pathlib import Path
p = Path("src/audio/callbacks.rs")
s = p.read_text()
old = """        *fake.muted.borrow_mut() = false;
        let restored = restore_endpoint_with_control(&mute_id, &mut saved, &fake);
        assert!(restored);
"""
new = """        *fake.muted.borrow_mut() = false;
        let restored = restore_endpoint_with_control(&mute_id, &mut saved, &fake);
        assert!(restored);
        // Rule 6.2 #5: the user changed the volume while the endpoint was owned;
        // the restore must not overwrite it with the old captured volume.
        assert!(*fake.scalar.borrow() == 0.9, "user volume change was overwritten by stale restore");
"""
assert old in s, "post-restore block not found"
p.write_text(s.replace(old, new))
print("test assertion added")
