#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_push_front(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_front(&h, "b");
    ft_list_push_front(&h, "a");
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    free(h->next);
    free(h);
    return 0;
}
