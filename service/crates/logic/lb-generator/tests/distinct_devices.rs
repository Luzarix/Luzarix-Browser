//! Profiles of one computer are different computers to a site without cookies (ADR 0018), as many as it can claim.

use std::cell::Cell;

use lb_api::methods::fingerprint::generate::FingerprintRequest;
use lb_catalog::builtin;
use lb_generator::{GenerateError, distinct, generate};
use lb_platform::host::{HostFacts, HostGpu, HostScreen};
use lb_profile_schema::device::look::{Look, Twins};
use lb_profile_schema::{Device, Seed};

fn host(cores: u16) -> HostFacts {
    HostFacts {
        os: "windows",
        arch: "x86_64",
        cores,
        gpus: vec![HostGpu::new("NVIDIA GeForce GTX 1660", Some(5966))],
        screens: vec![HostScreen {
            width: 1920,
            height: 1080,
            avail_width: 1920,
            avail_height: 1032,
            dpr: 1.0,
            primary: true,
            left: 0,
            top: 0,
            avail_left: 0,
            avail_top: 0,
        }],
        ..Default::default()
    }
}

/// `count` profiles made one after the other on a computer with `cores`, `behind_one` of them behind each address.
fn made(count: usize, cores: u16, behind_one: usize) -> Vec<Device> {
    let (host, catalog) = (host(cores), builtin::catalog().expect("catalogue"));
    let next = Cell::new(0u32);
    let draw = || -> Result<_, GenerateError> {
        let mut seed = [0u8; 32];
        seed[..4].copy_from_slice(&next.replace(next.get() + 1).to_le_bytes());
        let request = FingerprintRequest::default();
        generate(
            &request,
            &Seed::from_bytes(seed),
            catalog,
            false,
            Some(&host),
        )
    };
    let mut there: Vec<Device> = Vec::new();
    for number in 0..count {
        let twins = |look: &Look| twins(look, &there, number, behind_one);
        let device = distinct(draw, twins).expect("model").device;
        there.push(device);
    }
    there
}

/// The twins of profile `number` with `look` among the others.
fn twins(look: &Look, others: &[Device], number: usize, behind_one: usize) -> Twins {
    let mut twins = Twins::default();
    for (other, device) in others
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != number)
    {
        let same_address = other / behind_one == number / behind_one;
        twins.count(look, &Look::of(device), same_address);
    }
    twins
}

fn worst(devices: &[Device], behind_one: usize) -> Twins {
    let of = |(number, device)| twins(&Look::of(device), devices, number, behind_one);
    devices.iter().enumerate().map(of).max().unwrap_or_default()
}

/// `count` profiles of a computer with `cores` are as many computers.
fn as_many_computers(count: usize, cores: u16) {
    let devices = made(count, cores, 1);
    assert_eq!(worst(&devices, 1).anywhere, 0);
}

#[test]
fn many_profiles_are_as_many_computers() {
    as_many_computers(100, 6);
}

#[test]
fn many_profiles_of_a_weak_computer_are_as_many_computers() {
    as_many_computers(60, 4);
}

#[test]
fn many_profiles_of_a_strong_computer_are_as_many_computers() {
    as_many_computers(200, 16);
}

#[test]
fn profiles_behind_one_address_have_other_numbers_of_processors() {
    for (cores, behind_one) in [(6, 2), (16, 4)] {
        let devices = made(40, cores, behind_one);
        assert_eq!(
            worst(&devices, behind_one).at_one_address,
            0,
            "{cores} threads"
        );
    }
}

#[test]
fn when_the_numbers_run_out_the_other_differences_stay() {
    let devices = made(12, 6, 12);
    let worst = worst(&devices, 12);
    assert_eq!(worst.anywhere, 0);
    assert!((1..12).contains(&worst.at_one_address), "{worst:?}");
}
