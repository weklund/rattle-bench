pub fn mix_345(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(362);
    acc = helper_345_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6865);
    acc = helper_345_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6866);
    acc = helper_345_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6867);
    acc = helper_345_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6868);
    acc = helper_345_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6869);
    acc = helper_345_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6870);
    acc = helper_345_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6871);
    acc = helper_345_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6872);
    acc = helper_345_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6873);
    acc = helper_345_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6874);
    acc = helper_345_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6875);
    acc = helper_345_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6876);
    acc = helper_345_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6877);
    acc = helper_345_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6878);
    acc = helper_345_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6879);
    acc = helper_345_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6880);
    acc = helper_345_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6881);
    acc = helper_345_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6882);
    acc = helper_345_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6883);
    acc = helper_345_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6884);
    acc = helper_345_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6885);
    acc = helper_345_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6886);
    acc = helper_345_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6887);
    acc = helper_345_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6888);
    acc = helper_345_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6889);
    acc = helper_345_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6890);
    acc = helper_345_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6891);
    acc = helper_345_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6892);
    acc = helper_345_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6893);
    acc = helper_345_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6894);
    acc = helper_345_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6895);
    acc = helper_345_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6896);
    acc = helper_345_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6897);
    acc = helper_345_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6898);
    acc = helper_345_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6899);
    acc = helper_345_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6900);
    acc
}

pub fn helper_345_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(345);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10695)
}

pub fn helper_345_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(346);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10696)
}

pub fn helper_345_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(347);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10697)
}

pub fn helper_345_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(348);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10698)
}

pub fn helper_345_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(349);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10699)
}

pub fn helper_345_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(350);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10700)
}

pub fn helper_345_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(351);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10701)
}

pub fn helper_345_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(352);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10702)
}

pub fn helper_345_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(353);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10703)
}

pub fn helper_345_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(354);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10704)
}

pub fn helper_345_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(355);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10705)
}

pub fn helper_345_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(356);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10706)
}

pub fn helper_345_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(357);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10707)
}

pub fn helper_345_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(358);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10708)
}

pub fn helper_345_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(359);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10709)
}

pub fn helper_345_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(360);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10710)
}

pub fn helper_345_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(361);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10711)
}

pub fn helper_345_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(362);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10712)
}

pub fn helper_345_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(363);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10713)
}

pub fn helper_345_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(364);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10714)
}

pub fn helper_345_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(365);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10715)
}

pub fn helper_345_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(366);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10716)
}

pub fn helper_345_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(367);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10717)
}

pub fn helper_345_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(368);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10718)
}

pub fn helper_345_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(369);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10719)
}

pub fn helper_345_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(370);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10720)
}

pub fn helper_345_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(371);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10721)
}

pub fn helper_345_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(372);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10722)
}

pub fn helper_345_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(373);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10723)
}

pub fn helper_345_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(374);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10724)
}

pub fn helper_345_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(375);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10725)
}

pub fn helper_345_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(376);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10726)
}

pub fn helper_345_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(377);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10727)
}

pub fn helper_345_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(378);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10728)
}

pub fn helper_345_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(379);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10729)
}

pub fn helper_345_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(380);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10730)
}
