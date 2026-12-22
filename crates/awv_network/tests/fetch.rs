use std::io::{Read, Write};
use std::net::TcpListener;

#[test]
fn follows_redirects_on_a_local_server() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    std::thread::spawn(move || {
        let replies = [
            "HTTP/1.1 302 Found\r\nLocation: /b\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi",
        ];
        for reply in replies {
            let (mut stream, _) = server.accept().unwrap();
            let _ = stream.read(&mut [0; 2048]);
            stream.write_all(reply.as_bytes()).unwrap();
        }
    });
    let response = awv_network::fetch(&format!("{base}/a"), 100).unwrap();
    assert_eq!(response.url, format!("{base}/b"));
    assert_eq!((response.status, response.body.as_str()), (200, "hi"));
}

#[test]
fn decodes_arabic_windows_1256_and_rejects_other_schemes() {
    let page = b"<meta charset=windows-1256>\xc8";
    assert!(awv_network::decode(page, None).ends_with('\u{628}'));
    assert!(awv_network::fetch("file:///etc/passwd", 10).is_err());
}
