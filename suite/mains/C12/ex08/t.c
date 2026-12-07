#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_reverse(t_list **begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    ft_list_reverse(&h);
    printf("%s %s %s\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
