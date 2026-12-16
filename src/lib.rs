pub enum Abc {
    A,
    B,
    C,
}

impl TryFrom<char> for Abc {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'a' => Self::A,
            'b' => Self::B,
            'c' => Self::C,
            _ => return Err(format!("Bad char: {value}")),
        })
    }
}

pub enum Xyz {
    X,
    Y,
    Z,
}

impl TryFrom<char> for Xyz {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'x' => Self::X,
            'y' => Self::Y,
            'z' => Self::Z,
            _ => return Err(format!("Bad char: {value}")),
        })
    }
}

pub enum ValidChar {
    Abc(Abc),
    Xyz(Xyz),
}

impl TryFrom<char> for ValidChar {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Abc::try_from(value)
            .map(|abc| ValidChar::Abc(abc))
            .or_else(|_| Xyz::try_from(value).map(|xyz| ValidChar::Xyz(xyz)))
        // Ok(match Abc::try_from(value) {
        //     Ok(abc) => ValidChar::Abc(abc),
        //     Err(_) => match Xyz::try_from(value) {
        //         Ok(xyz) => ValidChar::Xyz(xyz),
        //         Err(e) => return Err(e)
        //     }
        // })
    }
}
