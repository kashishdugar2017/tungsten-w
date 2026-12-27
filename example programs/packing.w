struct BlankForm {
    owner: String,
    shirts: i32,
    suncream: i32
}

let mut bag = BlankForm {
    owner: String::from("augustus"),
    shirts: 4,
    suncream: 200
};

ensures bag.shirts at least 4
ensures bag.suncream at most 200
