pub fn mix_269(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(286);
    acc = helper_269_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5573);
    acc = helper_269_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5574);
    acc = helper_269_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5575);
    acc = helper_269_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5576);
    acc = helper_269_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5577);
    acc = helper_269_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5578);
    acc = helper_269_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5579);
    acc = helper_269_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5580);
    acc = helper_269_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5581);
    acc = helper_269_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5582);
    acc = helper_269_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5583);
    acc = helper_269_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5584);
    acc = helper_269_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5585);
    acc = helper_269_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5586);
    acc = helper_269_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5587);
    acc = helper_269_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5588);
    acc = helper_269_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5589);
    acc = helper_269_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5590);
    acc = helper_269_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5591);
    acc = helper_269_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5592);
    acc = helper_269_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5593);
    acc = helper_269_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5594);
    acc = helper_269_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5595);
    acc = helper_269_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5596);
    acc = helper_269_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5597);
    acc = helper_269_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5598);
    acc = helper_269_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5599);
    acc = helper_269_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5600);
    acc = helper_269_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5601);
    acc = helper_269_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5602);
    acc = helper_269_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5603);
    acc = helper_269_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5604);
    acc = helper_269_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5605);
    acc = helper_269_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5606);
    acc = helper_269_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5607);
    acc = helper_269_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5608);
    acc
}

pub fn helper_269_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(269);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8339)
}

pub fn helper_269_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(270);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8340)
}

pub fn helper_269_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(271);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8341)
}

pub fn helper_269_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(272);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8342)
}

pub fn helper_269_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(273);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8343)
}

pub fn helper_269_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(274);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8344)
}

pub fn helper_269_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(275);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8345)
}

pub fn helper_269_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(276);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8346)
}

pub fn helper_269_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(277);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8347)
}

pub fn helper_269_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(278);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8348)
}

pub fn helper_269_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(279);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8349)
}

pub fn helper_269_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(280);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8350)
}

pub fn helper_269_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(281);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8351)
}

pub fn helper_269_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(282);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8352)
}

pub fn helper_269_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(283);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8353)
}

pub fn helper_269_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(284);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8354)
}

pub fn helper_269_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(285);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8355)
}

pub fn helper_269_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(286);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8356)
}

pub fn helper_269_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(287);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8357)
}

pub fn helper_269_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(288);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8358)
}

pub fn helper_269_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(289);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8359)
}

pub fn helper_269_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(290);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8360)
}

pub fn helper_269_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(291);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8361)
}

pub fn helper_269_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(292);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8362)
}

pub fn helper_269_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(293);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8363)
}

pub fn helper_269_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(294);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8364)
}

pub fn helper_269_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(295);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8365)
}

pub fn helper_269_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(296);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8366)
}

pub fn helper_269_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(297);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8367)
}

pub fn helper_269_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(298);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8368)
}

pub fn helper_269_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(299);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8369)
}

pub fn helper_269_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(300);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8370)
}

pub fn helper_269_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(301);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8371)
}

pub fn helper_269_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(302);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8372)
}

pub fn helper_269_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(303);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8373)
}

pub fn helper_269_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(304);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8374)
}
