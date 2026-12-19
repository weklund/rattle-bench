pub fn mix_321(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(338);
    acc = helper_321_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6457);
    acc = helper_321_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6458);
    acc = helper_321_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6459);
    acc = helper_321_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6460);
    acc = helper_321_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6461);
    acc = helper_321_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6462);
    acc = helper_321_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6463);
    acc = helper_321_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6464);
    acc = helper_321_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6465);
    acc = helper_321_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6466);
    acc = helper_321_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6467);
    acc = helper_321_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6468);
    acc = helper_321_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6469);
    acc = helper_321_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6470);
    acc = helper_321_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6471);
    acc = helper_321_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6472);
    acc = helper_321_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6473);
    acc = helper_321_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6474);
    acc = helper_321_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6475);
    acc = helper_321_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6476);
    acc = helper_321_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6477);
    acc = helper_321_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6478);
    acc = helper_321_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6479);
    acc = helper_321_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6480);
    acc = helper_321_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6481);
    acc = helper_321_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6482);
    acc = helper_321_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6483);
    acc = helper_321_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6484);
    acc = helper_321_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6485);
    acc = helper_321_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6486);
    acc = helper_321_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6487);
    acc = helper_321_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6488);
    acc = helper_321_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6489);
    acc = helper_321_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6490);
    acc = helper_321_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6491);
    acc = helper_321_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6492);
    acc
}

pub fn helper_321_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(321);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9951)
}

pub fn helper_321_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(322);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9952)
}

pub fn helper_321_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(323);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9953)
}

pub fn helper_321_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(324);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9954)
}

pub fn helper_321_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(325);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9955)
}

pub fn helper_321_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(326);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9956)
}

pub fn helper_321_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(327);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9957)
}

pub fn helper_321_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(328);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9958)
}

pub fn helper_321_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(329);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9959)
}

pub fn helper_321_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(330);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9960)
}

pub fn helper_321_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(331);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9961)
}

pub fn helper_321_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(332);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9962)
}

pub fn helper_321_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(333);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9963)
}

pub fn helper_321_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(334);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9964)
}

pub fn helper_321_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(335);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9965)
}

pub fn helper_321_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(336);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9966)
}

pub fn helper_321_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(337);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9967)
}

pub fn helper_321_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(338);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9968)
}

pub fn helper_321_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(339);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9969)
}

pub fn helper_321_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(340);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9970)
}

pub fn helper_321_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(341);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9971)
}

pub fn helper_321_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(342);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9972)
}

pub fn helper_321_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(343);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9973)
}

pub fn helper_321_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(344);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9974)
}

pub fn helper_321_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(345);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9975)
}

pub fn helper_321_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(346);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9976)
}

pub fn helper_321_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(347);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9977)
}

pub fn helper_321_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(348);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9978)
}

pub fn helper_321_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(349);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9979)
}

pub fn helper_321_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(350);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9980)
}

pub fn helper_321_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(351);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9981)
}

pub fn helper_321_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(352);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9982)
}

pub fn helper_321_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(353);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9983)
}

pub fn helper_321_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(354);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9984)
}

pub fn helper_321_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(355);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9985)
}

pub fn helper_321_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(356);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9986)
}
