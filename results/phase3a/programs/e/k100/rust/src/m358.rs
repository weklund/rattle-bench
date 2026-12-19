pub fn mix_358(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(375);
    acc = helper_358_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7086);
    acc = helper_358_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7087);
    acc = helper_358_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7088);
    acc = helper_358_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7089);
    acc = helper_358_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7090);
    acc = helper_358_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7091);
    acc = helper_358_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7092);
    acc = helper_358_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7093);
    acc = helper_358_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7094);
    acc = helper_358_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7095);
    acc = helper_358_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7096);
    acc = helper_358_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7097);
    acc = helper_358_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7098);
    acc = helper_358_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7099);
    acc = helper_358_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7100);
    acc = helper_358_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7101);
    acc = helper_358_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7102);
    acc = helper_358_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7103);
    acc = helper_358_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7104);
    acc = helper_358_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7105);
    acc = helper_358_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7106);
    acc = helper_358_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7107);
    acc = helper_358_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7108);
    acc = helper_358_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7109);
    acc = helper_358_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7110);
    acc = helper_358_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7111);
    acc = helper_358_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7112);
    acc = helper_358_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7113);
    acc = helper_358_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7114);
    acc = helper_358_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7115);
    acc = helper_358_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7116);
    acc = helper_358_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7117);
    acc = helper_358_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7118);
    acc = helper_358_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7119);
    acc = helper_358_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7120);
    acc = helper_358_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7121);
    acc
}

pub fn helper_358_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(358);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11098)
}

pub fn helper_358_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(359);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11099)
}

pub fn helper_358_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(360);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11100)
}

pub fn helper_358_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(361);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11101)
}

pub fn helper_358_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(362);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11102)
}

pub fn helper_358_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(363);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11103)
}

pub fn helper_358_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(364);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11104)
}

pub fn helper_358_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(365);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11105)
}

pub fn helper_358_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(366);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11106)
}

pub fn helper_358_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(367);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11107)
}

pub fn helper_358_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(368);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11108)
}

pub fn helper_358_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(369);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11109)
}

pub fn helper_358_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(370);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11110)
}

pub fn helper_358_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(371);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11111)
}

pub fn helper_358_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(372);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11112)
}

pub fn helper_358_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(373);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11113)
}

pub fn helper_358_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(374);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11114)
}

pub fn helper_358_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(375);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11115)
}

pub fn helper_358_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(376);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11116)
}

pub fn helper_358_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(377);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11117)
}

pub fn helper_358_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(378);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11118)
}

pub fn helper_358_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(379);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11119)
}

pub fn helper_358_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(380);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11120)
}

pub fn helper_358_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(381);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11121)
}

pub fn helper_358_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(382);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11122)
}

pub fn helper_358_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(383);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11123)
}

pub fn helper_358_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(384);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11124)
}

pub fn helper_358_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(385);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11125)
}

pub fn helper_358_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(386);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11126)
}

pub fn helper_358_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(387);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11127)
}

pub fn helper_358_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(388);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11128)
}

pub fn helper_358_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(389);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11129)
}

pub fn helper_358_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(390);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11130)
}

pub fn helper_358_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(391);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11131)
}

pub fn helper_358_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(392);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11132)
}

pub fn helper_358_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(393);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11133)
}
