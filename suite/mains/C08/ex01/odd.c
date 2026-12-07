#include "ft_boolean.h"
#include "ft_boolean.h"
#include <stdio.h>
int main(int argc, char **argv){
    (void)argv;
    if (EVEN(argc - 1))
        printf("%s", EVEN_MSG);
    else
        printf("%s", ODD_MSG);
    printf("%d %d %d\n", TRUE, FALSE, SUCCESS);
    return SUCCESS;
}
