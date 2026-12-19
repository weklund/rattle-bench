pub fn mix_258(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(275);
    acc = helper_258_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5386);
    acc = helper_258_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5387);
    acc = helper_258_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5388);
    acc = helper_258_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5389);
    acc = helper_258_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5390);
    acc = helper_258_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5391);
    acc = helper_258_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5392);
    acc = helper_258_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5393);
    acc = helper_258_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5394);
    acc = helper_258_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5395);
    acc = helper_258_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5396);
    acc = helper_258_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5397);
    acc = helper_258_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5398);
    acc = helper_258_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5399);
    acc = helper_258_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5400);
    acc = helper_258_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5401);
    acc = helper_258_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5402);
    acc = helper_258_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5403);
    acc = helper_258_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5404);
    acc = helper_258_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5405);
    acc = helper_258_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5406);
    acc = helper_258_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5407);
    acc = helper_258_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5408);
    acc = helper_258_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5409);
    acc = helper_258_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5410);
    acc = helper_258_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5411);
    acc = helper_258_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5412);
    acc = helper_258_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5413);
    acc = helper_258_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5414);
    acc = helper_258_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5415);
    acc = helper_258_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5416);
    acc = helper_258_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5417);
    acc = helper_258_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5418);
    acc = helper_258_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5419);
    acc = helper_258_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5420);
    acc = helper_258_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5421);
    acc
}

pub fn helper_258_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(258);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7998)
}

pub fn helper_258_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(259);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7999)
}

pub fn helper_258_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(260);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8000)
}

pub fn helper_258_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(261);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8001)
}

pub fn helper_258_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(262);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8002)
}

pub fn helper_258_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(263);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8003)
}

pub fn helper_258_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(264);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8004)
}

pub fn helper_258_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(265);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8005)
}

pub fn helper_258_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(266);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8006)
}

pub fn helper_258_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(267);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8007)
}

pub fn helper_258_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(268);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8008)
}

pub fn helper_258_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(269);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8009)
}

pub fn helper_258_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(270);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8010)
}

pub fn helper_258_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(271);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8011)
}

pub fn helper_258_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(272);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8012)
}

pub fn helper_258_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(273);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8013)
}

pub fn helper_258_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(274);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8014)
}

pub fn helper_258_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(275);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8015)
}

pub fn helper_258_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(276);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8016)
}

pub fn helper_258_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(277);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8017)
}

pub fn helper_258_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(278);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8018)
}

pub fn helper_258_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(279);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8019)
}

pub fn helper_258_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(280);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8020)
}

pub fn helper_258_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(281);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8021)
}

pub fn helper_258_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(282);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8022)
}

pub fn helper_258_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(283);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8023)
}

pub fn helper_258_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(284);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8024)
}

pub fn helper_258_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(285);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8025)
}

pub fn helper_258_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(286);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8026)
}

pub fn helper_258_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(287);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8027)
}

pub fn helper_258_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(288);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8028)
}

pub fn helper_258_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(289);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8029)
}

pub fn helper_258_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(290);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8030)
}

pub fn helper_258_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(291);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8031)
}

pub fn helper_258_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(292);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8032)
}

pub fn helper_258_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(293);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8033)
}
