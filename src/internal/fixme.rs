use macro_pub::macro_pub;

#[macro_pub]
macro_rules! FIXME {
    ( $x: expr ) => {
        ceprintln!(
            "<r!,s>FIXME!!</>[{}:{}] <y!,s>{}</>\n",
            file!(),
            line!(),
            $x,
        );
    };
}
