pub fn mix_380(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(397);
    acc = helper_380_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7460);
    acc = helper_380_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7461);
    acc = helper_380_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7462);
    acc = helper_380_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7463);
    acc = helper_380_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7464);
    acc = helper_380_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7465);
    acc = helper_380_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7466);
    acc = helper_380_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7467);
    acc = helper_380_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7468);
    acc = helper_380_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7469);
    acc = helper_380_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7470);
    acc = helper_380_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7471);
    acc = helper_380_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7472);
    acc = helper_380_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7473);
    acc = helper_380_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7474);
    acc = helper_380_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7475);
    acc = helper_380_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7476);
    acc = helper_380_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7477);
    acc = helper_380_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7478);
    acc = helper_380_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7479);
    acc = helper_380_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7480);
    acc = helper_380_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7481);
    acc = helper_380_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7482);
    acc = helper_380_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7483);
    acc = helper_380_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7484);
    acc = helper_380_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7485);
    acc = helper_380_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7486);
    acc = helper_380_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7487);
    acc = helper_380_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7488);
    acc = helper_380_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7489);
    acc = helper_380_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7490);
    acc = helper_380_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7491);
    acc = helper_380_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7492);
    acc = helper_380_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7493);
    acc = helper_380_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7494);
    acc = helper_380_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7495);
    acc
}

pub fn helper_380_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(380);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11780)
}

pub fn helper_380_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(381);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11781)
}

pub fn helper_380_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(382);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11782)
}

pub fn helper_380_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(383);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11783)
}

pub fn helper_380_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(384);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11784)
}

pub fn helper_380_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(385);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11785)
}

pub fn helper_380_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(386);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11786)
}

pub fn helper_380_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(387);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11787)
}

pub fn helper_380_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(388);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11788)
}

pub fn helper_380_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(389);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11789)
}

pub fn helper_380_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(390);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11790)
}

pub fn helper_380_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(391);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11791)
}

pub fn helper_380_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(392);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11792)
}

pub fn helper_380_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(393);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11793)
}

pub fn helper_380_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(394);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11794)
}

pub fn helper_380_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(395);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11795)
}

pub fn helper_380_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(396);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11796)
}

pub fn helper_380_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(397);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11797)
}

pub fn helper_380_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(398);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11798)
}

pub fn helper_380_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(399);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11799)
}

pub fn helper_380_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(400);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11800)
}

pub fn helper_380_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(401);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11801)
}

pub fn helper_380_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(402);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11802)
}

pub fn helper_380_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(403);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11803)
}

pub fn helper_380_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(404);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11804)
}

pub fn helper_380_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(405);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11805)
}

pub fn helper_380_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(406);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11806)
}

pub fn helper_380_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(407);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11807)
}

pub fn helper_380_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(408);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11808)
}

pub fn helper_380_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(409);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11809)
}

pub fn helper_380_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(410);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11810)
}

pub fn helper_380_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(411);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11811)
}

pub fn helper_380_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(412);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11812)
}

pub fn helper_380_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(413);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11813)
}

pub fn helper_380_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(414);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11814)
}

pub fn helper_380_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(415);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11815)
}
