pub fn mix_307(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(324);
    acc = helper_307_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6219);
    acc = helper_307_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6220);
    acc = helper_307_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6221);
    acc = helper_307_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6222);
    acc = helper_307_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6223);
    acc = helper_307_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6224);
    acc = helper_307_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6225);
    acc = helper_307_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6226);
    acc = helper_307_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6227);
    acc = helper_307_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6228);
    acc = helper_307_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6229);
    acc = helper_307_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6230);
    acc = helper_307_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6231);
    acc = helper_307_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6232);
    acc = helper_307_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6233);
    acc = helper_307_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6234);
    acc = helper_307_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6235);
    acc = helper_307_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6236);
    acc = helper_307_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6237);
    acc = helper_307_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6238);
    acc = helper_307_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6239);
    acc = helper_307_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6240);
    acc = helper_307_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6241);
    acc = helper_307_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6242);
    acc = helper_307_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6243);
    acc = helper_307_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6244);
    acc = helper_307_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6245);
    acc = helper_307_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6246);
    acc = helper_307_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6247);
    acc = helper_307_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6248);
    acc = helper_307_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6249);
    acc = helper_307_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6250);
    acc = helper_307_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6251);
    acc = helper_307_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6252);
    acc = helper_307_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6253);
    acc = helper_307_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6254);
    acc
}

pub fn helper_307_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(307);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9517)
}

pub fn helper_307_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(308);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9518)
}

pub fn helper_307_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(309);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9519)
}

pub fn helper_307_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(310);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9520)
}

pub fn helper_307_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(311);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9521)
}

pub fn helper_307_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(312);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9522)
}

pub fn helper_307_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(313);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9523)
}

pub fn helper_307_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(314);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9524)
}

pub fn helper_307_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(315);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9525)
}

pub fn helper_307_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(316);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9526)
}

pub fn helper_307_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(317);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9527)
}

pub fn helper_307_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(318);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9528)
}

pub fn helper_307_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(319);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9529)
}

pub fn helper_307_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(320);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9530)
}

pub fn helper_307_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(321);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9531)
}

pub fn helper_307_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(322);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9532)
}

pub fn helper_307_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(323);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9533)
}

pub fn helper_307_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(324);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9534)
}

pub fn helper_307_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(325);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9535)
}

pub fn helper_307_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(326);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9536)
}

pub fn helper_307_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(327);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9537)
}

pub fn helper_307_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(328);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9538)
}

pub fn helper_307_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(329);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9539)
}

pub fn helper_307_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(330);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9540)
}

pub fn helper_307_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(331);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9541)
}

pub fn helper_307_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(332);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9542)
}

pub fn helper_307_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(333);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9543)
}

pub fn helper_307_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(334);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9544)
}

pub fn helper_307_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(335);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9545)
}

pub fn helper_307_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(336);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9546)
}

pub fn helper_307_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(337);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9547)
}

pub fn helper_307_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(338);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9548)
}

pub fn helper_307_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(339);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9549)
}

pub fn helper_307_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(340);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9550)
}

pub fn helper_307_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(341);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9551)
}

pub fn helper_307_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(342);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9552)
}
