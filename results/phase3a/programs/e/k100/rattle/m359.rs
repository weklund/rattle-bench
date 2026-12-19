pub fn mix_359(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(376);
    acc = helper_359_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7103);
    acc = helper_359_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7104);
    acc = helper_359_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7105);
    acc = helper_359_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7106);
    acc = helper_359_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7107);
    acc = helper_359_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7108);
    acc = helper_359_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7109);
    acc = helper_359_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7110);
    acc = helper_359_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7111);
    acc = helper_359_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7112);
    acc = helper_359_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7113);
    acc = helper_359_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7114);
    acc = helper_359_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7115);
    acc = helper_359_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7116);
    acc = helper_359_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7117);
    acc = helper_359_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7118);
    acc = helper_359_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7119);
    acc = helper_359_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7120);
    acc = helper_359_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7121);
    acc = helper_359_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7122);
    acc = helper_359_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7123);
    acc = helper_359_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7124);
    acc = helper_359_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7125);
    acc = helper_359_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7126);
    acc = helper_359_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7127);
    acc = helper_359_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7128);
    acc = helper_359_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7129);
    acc = helper_359_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7130);
    acc = helper_359_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7131);
    acc = helper_359_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7132);
    acc = helper_359_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7133);
    acc = helper_359_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7134);
    acc = helper_359_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7135);
    acc = helper_359_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7136);
    acc = helper_359_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7137);
    acc = helper_359_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7138);
    acc
}

pub fn helper_359_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(359);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11129)
}

pub fn helper_359_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(360);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11130)
}

pub fn helper_359_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(361);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11131)
}

pub fn helper_359_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(362);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11132)
}

pub fn helper_359_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(363);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11133)
}

pub fn helper_359_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(364);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11134)
}

pub fn helper_359_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(365);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11135)
}

pub fn helper_359_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(366);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11136)
}

pub fn helper_359_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(367);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11137)
}

pub fn helper_359_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(368);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11138)
}

pub fn helper_359_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(369);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11139)
}

pub fn helper_359_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(370);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11140)
}

pub fn helper_359_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(371);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11141)
}

pub fn helper_359_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(372);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11142)
}

pub fn helper_359_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(373);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11143)
}

pub fn helper_359_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(374);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11144)
}

pub fn helper_359_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(375);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11145)
}

pub fn helper_359_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(376);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11146)
}

pub fn helper_359_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(377);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11147)
}

pub fn helper_359_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(378);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11148)
}

pub fn helper_359_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(379);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11149)
}

pub fn helper_359_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(380);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11150)
}

pub fn helper_359_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(381);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11151)
}

pub fn helper_359_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(382);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11152)
}

pub fn helper_359_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(383);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11153)
}

pub fn helper_359_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(384);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11154)
}

pub fn helper_359_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(385);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11155)
}

pub fn helper_359_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(386);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11156)
}

pub fn helper_359_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(387);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11157)
}

pub fn helper_359_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(388);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11158)
}

pub fn helper_359_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(389);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11159)
}

pub fn helper_359_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(390);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11160)
}

pub fn helper_359_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(391);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11161)
}

pub fn helper_359_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(392);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11162)
}

pub fn helper_359_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(393);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11163)
}

pub fn helper_359_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(394);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11164)
}
