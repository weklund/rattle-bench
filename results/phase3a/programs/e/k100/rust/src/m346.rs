pub fn mix_346(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(363);
    acc = helper_346_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6882);
    acc = helper_346_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6883);
    acc = helper_346_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6884);
    acc = helper_346_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6885);
    acc = helper_346_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6886);
    acc = helper_346_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6887);
    acc = helper_346_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6888);
    acc = helper_346_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6889);
    acc = helper_346_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6890);
    acc = helper_346_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6891);
    acc = helper_346_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6892);
    acc = helper_346_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6893);
    acc = helper_346_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6894);
    acc = helper_346_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6895);
    acc = helper_346_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6896);
    acc = helper_346_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6897);
    acc = helper_346_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6898);
    acc = helper_346_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6899);
    acc = helper_346_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6900);
    acc = helper_346_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6901);
    acc = helper_346_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6902);
    acc = helper_346_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6903);
    acc = helper_346_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6904);
    acc = helper_346_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6905);
    acc = helper_346_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6906);
    acc = helper_346_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6907);
    acc = helper_346_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6908);
    acc = helper_346_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6909);
    acc = helper_346_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6910);
    acc = helper_346_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6911);
    acc = helper_346_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6912);
    acc = helper_346_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6913);
    acc = helper_346_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6914);
    acc = helper_346_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6915);
    acc = helper_346_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6916);
    acc = helper_346_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6917);
    acc
}

pub fn helper_346_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(346);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10726)
}

pub fn helper_346_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(347);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10727)
}

pub fn helper_346_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(348);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10728)
}

pub fn helper_346_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(349);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10729)
}

pub fn helper_346_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(350);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10730)
}

pub fn helper_346_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(351);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10731)
}

pub fn helper_346_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(352);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10732)
}

pub fn helper_346_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(353);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10733)
}

pub fn helper_346_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(354);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10734)
}

pub fn helper_346_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(355);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10735)
}

pub fn helper_346_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(356);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10736)
}

pub fn helper_346_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(357);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10737)
}

pub fn helper_346_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(358);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10738)
}

pub fn helper_346_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(359);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10739)
}

pub fn helper_346_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(360);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10740)
}

pub fn helper_346_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(361);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10741)
}

pub fn helper_346_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(362);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10742)
}

pub fn helper_346_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(363);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10743)
}

pub fn helper_346_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(364);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10744)
}

pub fn helper_346_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(365);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10745)
}

pub fn helper_346_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(366);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10746)
}

pub fn helper_346_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(367);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10747)
}

pub fn helper_346_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(368);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10748)
}

pub fn helper_346_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(369);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10749)
}

pub fn helper_346_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(370);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10750)
}

pub fn helper_346_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(371);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10751)
}

pub fn helper_346_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(372);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10752)
}

pub fn helper_346_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(373);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10753)
}

pub fn helper_346_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(374);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10754)
}

pub fn helper_346_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(375);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10755)
}

pub fn helper_346_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(376);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10756)
}

pub fn helper_346_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(377);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10757)
}

pub fn helper_346_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(378);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10758)
}

pub fn helper_346_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(379);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10759)
}

pub fn helper_346_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(380);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10760)
}

pub fn helper_346_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(381);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10761)
}
