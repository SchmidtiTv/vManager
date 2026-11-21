use super::*;

/// `size` compressible bytes that need a dictionary reaching back further than one block.
fn repetitive(size: usize, block: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut seed = vec![0u8; block];
    for chunk in seed.chunks_mut(8) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let bytes = state.to_le_bytes();
        chunk.copy_from_slice(&bytes[..chunk.len()]);
    }

    seed.iter().copied().cycle().take(size).collect()
}

/// A multi-block archive must read back byte for byte; a small block size avoids compressing a gigabyte.
#[test]
fn a_multi_block_archive_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("big");
    std::fs::create_dir(&source).unwrap();

    // Four repeats of one block, so a match across a block boundary is worth a lot.
    let content = repetitive(512 * 1024, 128 * 1024);
    for index in 0..4 {
        std::fs::write(source.join(format!("part{index}.bin")), &content).unwrap();
    }

    let options = Options {
        level: 0,
        ..Options::default()
    };
    let split = dir.path().join("split.7z");
    write_archive(&source, &split, &options, 512 * 1024).unwrap();

    let out = dir.path().join("restored");
    sevenz_rust2::decompress_file(&split, &out).unwrap();
    for index in 0..4 {
        assert_eq!(
            std::fs::read(out.join(format!("big/part{index}.bin"))).unwrap(),
            content,
            "part{index}.bin came back different"
        );
    }

    // Each block starts with an empty dictionary, so this fails if everything went into one block.
    let single = dir.path().join("single.7z");
    write_archive(&source, &single, &options, MAX_BLOCK_BYTES).unwrap();
    let (split_bytes, single_bytes) = (
        std::fs::metadata(&split).unwrap().len(),
        std::fs::metadata(&single).unwrap().len(),
    );
    assert!(
        split_bytes > single_bytes,
        "the block size did not take effect: {split_bytes} bytes split vs {single_bytes} in one block"
    );
}

/// A file bigger than the block size is stored alone in a block, not split.
#[test]
fn a_file_larger_than_a_block_is_stored_whole() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("big");
    std::fs::create_dir(&source).unwrap();
    let content = repetitive(1024 * 1024, 128 * 1024);
    std::fs::write(source.join("huge.bin"), &content).unwrap();
    std::fs::write(source.join("small.txt"), "after the huge one").unwrap();

    let dest = dir.path().join("out.7z");
    let options = Options {
        level: 0,
        ..Options::default()
    };
    write_archive(&source, &dest, &options, 64 * 1024).unwrap();

    let out = dir.path().join("restored");
    sevenz_rust2::decompress_file(&dest, &out).unwrap();
    assert_eq!(std::fs::read(out.join("big/huge.bin")).unwrap(), content);
    assert_eq!(
        std::fs::read_to_string(out.join("big/small.txt")).unwrap(),
        "after the huge one"
    );
}

/// A compressor panic must come back as a failure for that one folder.
#[test]
fn a_panic_while_compressing_becomes_an_error() {
    let err = catch_panics(Path::new("/tools/blender/4.1"), || -> Result<()> {
        panic!("index out of bounds: the len is 12853521")
    })
    .unwrap_err();

    assert!(matches!(err, Error::Archive(_)));
    let message = err.to_string();
    assert!(message.contains("panicked"), "{message}");
    assert!(message.contains("12853521"), "{message}");
    assert!(message.contains("4.1"), "{message}");
}
