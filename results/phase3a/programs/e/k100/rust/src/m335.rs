pub fn mix_335(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(352);
    acc = helper_335_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6695);
    acc = helper_335_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6696);
    acc = helper_335_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6697);
    acc = helper_335_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6698);
    acc = helper_335_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6699);
    acc = helper_335_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6700);
    acc = helper_335_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6701);
    acc = helper_335_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6702);
    acc = helper_335_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6703);
    acc = helper_335_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6704);
    acc = helper_335_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6705);
    acc = helper_335_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6706);
    acc = helper_335_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6707);
    acc = helper_335_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6708);
    acc = helper_335_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6709);
    acc = helper_335_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6710);
    acc = helper_335_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6711);
    acc = helper_335_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6712);
    acc = helper_335_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6713);
    acc = helper_335_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6714);
    acc = helper_335_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6715);
    acc = helper_335_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6716);
    acc = helper_335_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6717);
    acc = helper_335_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6718);
    acc = helper_335_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6719);
    acc = helper_335_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6720);
    acc = helper_335_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6721);
    acc = helper_335_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6722);
    acc = helper_335_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6723);
    acc = helper_335_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6724);
    acc = helper_335_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6725);
    acc = helper_335_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6726);
    acc = helper_335_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6727);
    acc = helper_335_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6728);
    acc = helper_335_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6729);
    acc = helper_335_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6730);
    acc
}

pub fn helper_335_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(335);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10385)
}

pub fn helper_335_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(336);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10386)
}

pub fn helper_335_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(337);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10387)
}

pub fn helper_335_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(338);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10388)
}

pub fn helper_335_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(339);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10389)
}

pub fn helper_335_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(340);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10390)
}

pub fn helper_335_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(341);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10391)
}

pub fn helper_335_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(342);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10392)
}

pub fn helper_335_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(343);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10393)
}

pub fn helper_335_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(344);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10394)
}

pub fn helper_335_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(345);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10395)
}

pub fn helper_335_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(346);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10396)
}

pub fn helper_335_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(347);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10397)
}

pub fn helper_335_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(348);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10398)
}

pub fn helper_335_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(349);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10399)
}

pub fn helper_335_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(350);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10400)
}

pub fn helper_335_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(351);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10401)
}

pub fn helper_335_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(352);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10402)
}

pub fn helper_335_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(353);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10403)
}

pub fn helper_335_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(354);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10404)
}

pub fn helper_335_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(355);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10405)
}

pub fn helper_335_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(356);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10406)
}

pub fn helper_335_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(357);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10407)
}

pub fn helper_335_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(358);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10408)
}

pub fn helper_335_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(359);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10409)
}

pub fn helper_335_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(360);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10410)
}

pub fn helper_335_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(361);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10411)
}

pub fn helper_335_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(362);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10412)
}

pub fn helper_335_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(363);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10413)
}

pub fn helper_335_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(364);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10414)
}

pub fn helper_335_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(365);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10415)
}

pub fn helper_335_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(366);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10416)
}

pub fn helper_335_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(367);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10417)
}

pub fn helper_335_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(368);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10418)
}

pub fn helper_335_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(369);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10419)
}

pub fn helper_335_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(370);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10420)
}
