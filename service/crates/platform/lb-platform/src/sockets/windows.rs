//! The socket tables of the IP helper library, and the options of Winsock no portable library has.

use std::ffi::c_void;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::os::windows::io::AsRawSocket;
use std::ptr;

use socket2::SockRef;
use tokio::net::TcpSocket;
use windows_sys::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetExtendedTcpTable, GetExtendedUdpTable, GetUnicastIpAddressTable,
    MIB_TCP_STATE_LISTEN, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, MIB_UDP6ROW_OWNER_PID,
    MIB_UDPROW_OWNER_PID, MIB_UNICASTIPADDRESS_TABLE, TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, AF_UNSPEC, SIO_TCP_INITIAL_RTO, SO_RANDOMIZE_PORT, SOCKET, SOL_SOCKET,
    TCP_INITIAL_RTO_DEFAULT_RTT, TCP_INITIAL_RTO_NO_SYN_RETRANSMISSIONS,
    TCP_INITIAL_RTO_PARAMETERS, WSAEADDRINUSE, WSAENOBUFS, WSAIoctl, setsockopt,
};

use super::Socket;

/// How often a table that grows between the two calls is asked again.
const TRIES: usize = 5;

fn check(code: u32) -> io::Result<()> {
    match code {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

/// The table `read` writes, as its 32-bit words: the number of rows, then the rows.
fn table(read: impl Fn(*mut c_void, *mut u32) -> u32) -> io::Result<Vec<u32>> {
    let mut size = 0u32;
    let mut code = read(ptr::null_mut(), &mut size);
    for _ in 0..TRIES {
        if code != ERROR_INSUFFICIENT_BUFFER {
            break;
        }
        let mut words = vec![0u32; (size as usize).div_ceil(4) + 1];
        code = read(words.as_mut_ptr().cast(), &mut size);
        if code == 0 {
            return Ok(words);
        }
    }
    check(code).map(|()| vec![0])
}

/// The rows of a table whose row type is `T`.
///
/// # Safety
/// `T` must be the row structure of the table: made of 32-bit fields and byte arrays, valid for any bits.
unsafe fn rows<T: Copy>(words: &[u32]) -> Vec<T> {
    let room = (words.len() - 1) * 4 / std::mem::size_of::<T>();
    let count = (words[0] as usize).min(room);
    // SAFETY: `count` rows lie inside `words`; the caller vouches for the type, whose alignment is that of u32.
    unsafe { std::slice::from_raw_parts(words[1..].as_ptr().cast::<T>(), count) }.to_vec()
}

/// A port as the tables keep it: network order in the low half.
fn port(value: u32) -> u16 {
    u16::from_be(value as u16)
}

fn four(address: u32, at: u32) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::from(address.to_ne_bytes()), port(at)))
}

fn six(address: [u8; 16], at: u32) -> SocketAddr {
    SocketAddr::from((Ipv6Addr::from(address), port(at)))
}

fn tcp(family: u16) -> io::Result<Vec<u32>> {
    // SAFETY: the table writes at most the size it is given into the buffer.
    table(|to, size| unsafe {
        GetExtendedTcpTable(to, size, 0, u32::from(family), TCP_TABLE_OWNER_PID_ALL, 0)
    })
}

fn udp(family: u16) -> io::Result<Vec<u32>> {
    // SAFETY: the table writes at most the size it is given into the buffer.
    table(|to, size| unsafe {
        GetExtendedUdpTable(to, size, 0, u32::from(family), UDP_TABLE_OWNER_PID, 0)
    })
}

pub(super) fn of_processes(pids: &[u32]) -> io::Result<Vec<Socket>> {
    let connected = |state: u32| state != MIB_TCP_STATE_LISTEN as u32;
    let mut found = Vec::new();
    // SAFETY: each table is read with the row structure of its class and family.
    let (tcp4, tcp6, udp4, udp6) = unsafe {
        (
            rows::<MIB_TCPROW_OWNER_PID>(&tcp(AF_INET)?),
            rows::<MIB_TCP6ROW_OWNER_PID>(&tcp(AF_INET6)?),
            rows::<MIB_UDPROW_OWNER_PID>(&udp(AF_INET)?),
            rows::<MIB_UDP6ROW_OWNER_PID>(&udp(AF_INET6)?),
        )
    };
    let ours = |pid: u32| pids.contains(&pid);
    for row in tcp4
        .iter()
        .filter(|r| ours(r.dwOwningPid) && connected(r.dwState))
    {
        let remote = four(row.dwRemoteAddr, row.dwRemotePort);
        found.push(Socket::Connection { remote });
    }
    for row in tcp6
        .iter()
        .filter(|r| ours(r.dwOwningPid) && connected(r.dwState))
    {
        let remote = six(row.ucRemoteAddr, row.dwRemotePort);
        found.push(Socket::Connection { remote });
    }
    for row in udp4.iter().filter(|r| ours(r.dwOwningPid)) {
        let local = four(row.dwLocalAddr, row.dwLocalPort);
        found.push(Socket::Datagrams { local });
    }
    for row in udp6.iter().filter(|r| ours(r.dwOwningPid)) {
        let local = six(row.ucLocalAddr, row.dwLocalPort);
        found.push(Socket::Datagrams { local });
    }
    Ok(found)
}

pub(super) fn own_addresses() -> io::Result<Vec<IpAddr>> {
    let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = ptr::null_mut();
    // SAFETY: `table` receives a table of the library's own, freed below.
    check(unsafe { GetUnicastIpAddressTable(AF_UNSPEC, &mut table) })?;
    // SAFETY: the table holds `NumEntries` rows after its header; the family says which part of the address is set.
    let found = unsafe {
        let count = (*table).NumEntries as usize;
        std::slice::from_raw_parts((&raw const (*table).Table).cast(), count)
            .iter()
            .filter_map(address_of)
            .collect()
    };
    // SAFETY: the table given by the call above, freed once.
    unsafe { FreeMibTable(table.cast()) };
    Ok(found)
}

pub(super) fn take_first_refusal(socket: &TcpSocket) -> io::Result<()> {
    let wanted = TCP_INITIAL_RTO_PARAMETERS {
        Rtt: TCP_INITIAL_RTO_DEFAULT_RTT as u16,
        // The header defines it as a byte, (UCHAR)-2.
        MaxSynRetransmissions: TCP_INITIAL_RTO_NO_SYN_RETRANSMISSIONS as u8,
    };
    let mut written = 0u32;
    // SAFETY: the socket is open for the whole call; the input is the structure this control code takes, with its size;
    // nothing is written but `written`, and the call is not overlapped.
    let code = unsafe {
        WSAIoctl(
            socket.as_raw_socket() as SOCKET,
            SIO_TCP_INITIAL_RTO,
            (&raw const wanted).cast(),
            std::mem::size_of::<TCP_INITIAL_RTO_PARAMETERS>() as u32,
            ptr::null_mut(),
            0,
            &mut written,
            ptr::null_mut(),
            None,
        )
    };
    match code {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

pub(super) fn take_random_port(socket: SockRef<'_>) -> io::Result<()> {
    let wanted = 1i32;
    // SAFETY: the socket is open for the whole call; the option takes a number of four bytes, which is what is given.
    let code = unsafe {
        setsockopt(
            socket.as_raw_socket() as SOCKET,
            SOL_SOCKET,
            SO_RANDOMIZE_PORT,
            (&raw const wanted).cast(),
            std::mem::size_of::<i32>() as i32,
        )
    };
    match code {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

pub(super) fn is_refusal_of_port(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(WSAENOBUFS | WSAEADDRINUSE))
}

fn address_of(
    row: &windows_sys::Win32::NetworkManagement::IpHelper::MIB_UNICASTIPADDRESS_ROW,
) -> Option<IpAddr> {
    // SAFETY: `si_family` lies at the start of every form of the union and names the form that is set.
    unsafe {
        match row.Address.si_family {
            AF_INET => {
                let bits = row.Address.Ipv4.sin_addr.S_un.S_addr;
                Some(Ipv4Addr::from(bits.to_ne_bytes()).into())
            }
            AF_INET6 => Some(Ipv6Addr::from(row.Address.Ipv6.sin6_addr.u.Byte).into()),
            _ => None,
        }
    }
}
