pub fn mix_312(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(329);
    acc = helper_312_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6304);
    acc = helper_312_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6305);
    acc = helper_312_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6306);
    acc = helper_312_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6307);
    acc = helper_312_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6308);
    acc = helper_312_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6309);
    acc = helper_312_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6310);
    acc = helper_312_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6311);
    acc = helper_312_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6312);
    acc = helper_312_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6313);
    acc = helper_312_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6314);
    acc = helper_312_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6315);
    acc = helper_312_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6316);
    acc = helper_312_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6317);
    acc = helper_312_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6318);
    acc = helper_312_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6319);
    acc = helper_312_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6320);
    acc = helper_312_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6321);
    acc = helper_312_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6322);
    acc = helper_312_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6323);
    acc = helper_312_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6324);
    acc = helper_312_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6325);
    acc = helper_312_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6326);
    acc = helper_312_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6327);
    acc = helper_312_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6328);
    acc = helper_312_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6329);
    acc = helper_312_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6330);
    acc = helper_312_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6331);
    acc = helper_312_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6332);
    acc = helper_312_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6333);
    acc = helper_312_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6334);
    acc = helper_312_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6335);
    acc = helper_312_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6336);
    acc = helper_312_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6337);
    acc = helper_312_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6338);
    acc = helper_312_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6339);
    acc
}

pub fn helper_312_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(312);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9672)
}

pub fn helper_312_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(313);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9673)
}

pub fn helper_312_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(314);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9674)
}

pub fn helper_312_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(315);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9675)
}

pub fn helper_312_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(316);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9676)
}

pub fn helper_312_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(317);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9677)
}

pub fn helper_312_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(318);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9678)
}

pub fn helper_312_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(319);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9679)
}

pub fn helper_312_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(320);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9680)
}

pub fn helper_312_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(321);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9681)
}

pub fn helper_312_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(322);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9682)
}

pub fn helper_312_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(323);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9683)
}

pub fn helper_312_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(324);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9684)
}

pub fn helper_312_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(325);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9685)
}

pub fn helper_312_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(326);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9686)
}

pub fn helper_312_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(327);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9687)
}

pub fn helper_312_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(328);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9688)
}

pub fn helper_312_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(329);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9689)
}

pub fn helper_312_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(330);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9690)
}

pub fn helper_312_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(331);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9691)
}

pub fn helper_312_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(332);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9692)
}

pub fn helper_312_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(333);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9693)
}

pub fn helper_312_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(334);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9694)
}

pub fn helper_312_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(335);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9695)
}

pub fn helper_312_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(336);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9696)
}

pub fn helper_312_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(337);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9697)
}

pub fn helper_312_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(338);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9698)
}

pub fn helper_312_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(339);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9699)
}

pub fn helper_312_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(340);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9700)
}

pub fn helper_312_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(341);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9701)
}

pub fn helper_312_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(342);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9702)
}

pub fn helper_312_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(343);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9703)
}

pub fn helper_312_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(344);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9704)
}

pub fn helper_312_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(345);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9705)
}

pub fn helper_312_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(346);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9706)
}

pub fn helper_312_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(347);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9707)
}
