"""The anchored edits of `30-network/tunnel-errors.patch`: Chrome's SOCKS5 client keeps why the server did not connect.
The transparent mode makes of the gateway's reply the error a computer's own connection has
(`luzarix/network/transparent_tcp_socket.cc`); with `ERR_SOCKS_CONNECTION_FAILED` for all of them Chrome acts otherwise,
and a site that asks for reports of failed connections (Network Error Logging) is told an error no direct one has."""

PATCH = "luzarix/30-network/tunnel-errors.patch"

EDITS = {
    "net/socket/socks5_client_socket.h": [
        ("  int GetPeerAddress(IPEndPoint* address) const override;\n"
         "  int GetLocalAddress(IPEndPoint* address) const override;\n",
         "  int GetPeerAddress(IPEndPoint* address) const override;\n"
         "  int GetLocalAddress(IPEndPoint* address) const override;\n\n"
         "  // Luzarix: the server's reply (RFC 1928, `REP`) when it did not connect.\n"
         "  uint8_t refusal() const { return refusal_; }\n"),
        ("  State next_state_ = STATE_NONE;\n",
         "  State next_state_ = STATE_NONE;\n\n  uint8_t refusal_ = 0;  // Luzarix\n"),
    ],
    "net/socket/socks5_client_socket.cc": [
        ('                                     "error_code", read_data[1]);\n',
         '                                     "error_code", read_data[1]);\n      refusal_ = read_data[1];  // Luzarix\n'),
    ],
}
