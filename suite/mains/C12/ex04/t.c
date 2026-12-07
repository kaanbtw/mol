#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_push_back(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_back(&h, "a");
    ft_list_push_back(&h, "b");
    printf("%s %s\n", (char *)h->data, (char *)h->next->data);
    free(h->next); free(h);
    return 0;
}
