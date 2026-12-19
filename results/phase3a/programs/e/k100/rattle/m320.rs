pub fn mix_320(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(337);
    acc = helper_320_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6440);
    acc = helper_320_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6441);
    acc = helper_320_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6442);
    acc = helper_320_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6443);
    acc = helper_320_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6444);
    acc = helper_320_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6445);
    acc = helper_320_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6446);
    acc = helper_320_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6447);
    acc = helper_320_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6448);
    acc = helper_320_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6449);
    acc = helper_320_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6450);
    acc = helper_320_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6451);
    acc = helper_320_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6452);
    acc = helper_320_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6453);
    acc = helper_320_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6454);
    acc = helper_320_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6455);
    acc = helper_320_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6456);
    acc = helper_320_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6457);
    acc = helper_320_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6458);
    acc = helper_320_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6459);
    acc = helper_320_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6460);
    acc = helper_320_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6461);
    acc = helper_320_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6462);
    acc = helper_320_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6463);
    acc = helper_320_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6464);
    acc = helper_320_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6465);
    acc = helper_320_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6466);
    acc = helper_320_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6467);
    acc = helper_320_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6468);
    acc = helper_320_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6469);
    acc = helper_320_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6470);
    acc = helper_320_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6471);
    acc = helper_320_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6472);
    acc = helper_320_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6473);
    acc = helper_320_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6474);
    acc = helper_320_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6475);
    acc
}

pub fn helper_320_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(320);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9920)
}

pub fn helper_320_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(321);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9921)
}

pub fn helper_320_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(322);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9922)
}

pub fn helper_320_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(323);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9923)
}

pub fn helper_320_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(324);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9924)
}

pub fn helper_320_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(325);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9925)
}

pub fn helper_320_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(326);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9926)
}

pub fn helper_320_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(327);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9927)
}

pub fn helper_320_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(328);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9928)
}

pub fn helper_320_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(329);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9929)
}

pub fn helper_320_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(330);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9930)
}

pub fn helper_320_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(331);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9931)
}

pub fn helper_320_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(332);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9932)
}

pub fn helper_320_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(333);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9933)
}

pub fn helper_320_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(334);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9934)
}

pub fn helper_320_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(335);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9935)
}

pub fn helper_320_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(336);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9936)
}

pub fn helper_320_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(337);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9937)
}

pub fn helper_320_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(338);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9938)
}

pub fn helper_320_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(339);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9939)
}

pub fn helper_320_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(340);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9940)
}

pub fn helper_320_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(341);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9941)
}

pub fn helper_320_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(342);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9942)
}

pub fn helper_320_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(343);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9943)
}

pub fn helper_320_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(344);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9944)
}

pub fn helper_320_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(345);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9945)
}

pub fn helper_320_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(346);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9946)
}

pub fn helper_320_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(347);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9947)
}

pub fn helper_320_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(348);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9948)
}

pub fn helper_320_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(349);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9949)
}

pub fn helper_320_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(350);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9950)
}

pub fn helper_320_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(351);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9951)
}

pub fn helper_320_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(352);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9952)
}

pub fn helper_320_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(353);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9953)
}

pub fn helper_320_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(354);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9954)
}

pub fn helper_320_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(355);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9955)
}
