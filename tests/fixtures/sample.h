#ifndef SAMPLE_H
#define SAMPLE_H

void init(void);
int get_value(void);

struct Config {
    int port;
    const char* host;
};

#endif
