pub fn mix_316(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(333);
    acc = helper_316_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6372);
    acc = helper_316_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6373);
    acc = helper_316_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6374);
    acc = helper_316_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6375);
    acc = helper_316_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6376);
    acc = helper_316_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6377);
    acc = helper_316_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6378);
    acc = helper_316_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6379);
    acc = helper_316_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6380);
    acc = helper_316_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6381);
    acc = helper_316_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6382);
    acc = helper_316_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6383);
    acc = helper_316_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6384);
    acc = helper_316_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6385);
    acc = helper_316_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6386);
    acc = helper_316_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6387);
    acc = helper_316_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6388);
    acc = helper_316_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6389);
    acc = helper_316_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6390);
    acc = helper_316_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6391);
    acc = helper_316_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6392);
    acc = helper_316_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6393);
    acc = helper_316_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6394);
    acc = helper_316_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6395);
    acc = helper_316_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6396);
    acc = helper_316_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6397);
    acc = helper_316_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6398);
    acc = helper_316_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6399);
    acc = helper_316_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6400);
    acc = helper_316_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6401);
    acc = helper_316_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6402);
    acc = helper_316_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6403);
    acc = helper_316_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6404);
    acc = helper_316_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6405);
    acc = helper_316_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6406);
    acc = helper_316_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6407);
    acc
}

pub fn helper_316_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(316);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9796)
}

pub fn helper_316_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(317);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9797)
}

pub fn helper_316_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(318);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9798)
}

pub fn helper_316_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(319);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9799)
}

pub fn helper_316_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(320);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9800)
}

pub fn helper_316_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(321);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9801)
}

pub fn helper_316_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(322);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9802)
}

pub fn helper_316_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(323);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9803)
}

pub fn helper_316_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(324);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9804)
}

pub fn helper_316_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(325);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9805)
}

pub fn helper_316_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(326);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9806)
}

pub fn helper_316_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(327);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9807)
}

pub fn helper_316_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(328);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9808)
}

pub fn helper_316_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(329);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9809)
}

pub fn helper_316_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(330);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9810)
}

pub fn helper_316_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(331);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9811)
}

pub fn helper_316_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(332);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9812)
}

pub fn helper_316_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(333);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9813)
}

pub fn helper_316_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(334);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9814)
}

pub fn helper_316_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(335);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9815)
}

pub fn helper_316_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(336);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9816)
}

pub fn helper_316_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(337);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9817)
}

pub fn helper_316_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(338);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9818)
}

pub fn helper_316_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(339);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9819)
}

pub fn helper_316_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(340);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9820)
}

pub fn helper_316_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(341);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9821)
}

pub fn helper_316_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(342);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9822)
}

pub fn helper_316_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(343);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9823)
}

pub fn helper_316_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(344);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9824)
}

pub fn helper_316_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(345);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9825)
}

pub fn helper_316_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(346);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9826)
}

pub fn helper_316_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(347);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9827)
}

pub fn helper_316_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(348);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9828)
}

pub fn helper_316_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(349);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9829)
}

pub fn helper_316_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(350);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9830)
}

pub fn helper_316_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(351);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9831)
}
