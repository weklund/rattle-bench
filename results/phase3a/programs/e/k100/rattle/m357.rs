pub fn mix_357(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(374);
    acc = helper_357_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7069);
    acc = helper_357_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7070);
    acc = helper_357_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7071);
    acc = helper_357_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7072);
    acc = helper_357_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7073);
    acc = helper_357_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7074);
    acc = helper_357_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7075);
    acc = helper_357_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7076);
    acc = helper_357_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7077);
    acc = helper_357_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7078);
    acc = helper_357_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7079);
    acc = helper_357_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7080);
    acc = helper_357_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7081);
    acc = helper_357_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7082);
    acc = helper_357_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7083);
    acc = helper_357_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7084);
    acc = helper_357_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7085);
    acc = helper_357_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7086);
    acc = helper_357_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7087);
    acc = helper_357_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7088);
    acc = helper_357_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7089);
    acc = helper_357_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7090);
    acc = helper_357_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7091);
    acc = helper_357_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7092);
    acc = helper_357_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7093);
    acc = helper_357_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7094);
    acc = helper_357_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7095);
    acc = helper_357_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7096);
    acc = helper_357_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7097);
    acc = helper_357_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7098);
    acc = helper_357_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7099);
    acc = helper_357_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7100);
    acc = helper_357_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7101);
    acc = helper_357_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7102);
    acc = helper_357_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7103);
    acc = helper_357_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7104);
    acc
}

pub fn helper_357_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(357);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11067)
}

pub fn helper_357_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(358);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11068)
}

pub fn helper_357_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(359);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11069)
}

pub fn helper_357_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(360);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11070)
}

pub fn helper_357_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(361);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11071)
}

pub fn helper_357_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(362);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11072)
}

pub fn helper_357_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(363);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11073)
}

pub fn helper_357_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(364);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11074)
}

pub fn helper_357_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(365);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11075)
}

pub fn helper_357_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(366);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11076)
}

pub fn helper_357_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(367);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11077)
}

pub fn helper_357_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(368);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11078)
}

pub fn helper_357_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(369);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11079)
}

pub fn helper_357_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(370);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11080)
}

pub fn helper_357_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(371);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11081)
}

pub fn helper_357_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(372);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11082)
}

pub fn helper_357_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(373);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11083)
}

pub fn helper_357_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(374);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11084)
}

pub fn helper_357_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(375);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11085)
}

pub fn helper_357_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(376);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11086)
}

pub fn helper_357_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(377);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11087)
}

pub fn helper_357_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(378);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11088)
}

pub fn helper_357_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(379);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11089)
}

pub fn helper_357_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(380);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11090)
}

pub fn helper_357_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(381);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11091)
}

pub fn helper_357_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(382);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11092)
}

pub fn helper_357_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(383);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11093)
}

pub fn helper_357_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(384);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11094)
}

pub fn helper_357_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(385);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11095)
}

pub fn helper_357_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(386);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11096)
}

pub fn helper_357_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(387);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11097)
}

pub fn helper_357_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(388);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11098)
}

pub fn helper_357_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(389);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11099)
}

pub fn helper_357_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(390);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11100)
}

pub fn helper_357_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(391);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11101)
}

pub fn helper_357_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(392);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11102)
}
