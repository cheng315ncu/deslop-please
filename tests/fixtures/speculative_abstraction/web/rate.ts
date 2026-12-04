interface RateSource {
    rate(): number;
}

class Local {
    rate(): number { return 1; }
}

class Static {
    static rate(): number { return 2; }
}

class Private {
    private rate(): number { return 3; }
}
