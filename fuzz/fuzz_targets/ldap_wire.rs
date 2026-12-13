#![no_main]

use libfuzzer_sys::fuzz_target;
use pegasus_ldap::{MAX_FRAME_LEN, Request, decode, frame_len, read_frame};

fn check_request(input: &[u8]) {
    let Ok(message) = decode(input) else {
        return;
    };
    assert!(message.id > 0);
    assert_eq!(frame_len(input), Ok(input.len()));
    if let Request::Search(search) = message.request {
        assert!(search.scope <= 2);
        assert!(search.attributes.iter().count() <= 32);
    }
}

fuzz_target!(|input: &[u8]| {
    check_request(input);

    let mut remaining = input;
    let mut buffer = [0; MAX_FRAME_LEN];
    loop {
        let before = remaining;
        let received = read_frame(&mut remaining, &mut buffer);
        let length = match frame_len(before) {
            Ok(length) if length <= before.len() => length,
            _ if before.is_empty() => {
                assert!(matches!(received, Ok(None)));
                break;
            }
            _ => {
                assert!(received.is_err());
                break;
            }
        };
        let frame = received.expect("quadro completo").expect("quadro presente");
        assert!((2..=MAX_FRAME_LEN).contains(&frame.len()));
        assert_eq!(frame, &before[..length]);
        assert_eq!(remaining, &before[length..]);
        check_request(frame);
    }
});
